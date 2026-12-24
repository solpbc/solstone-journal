// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use axum::Extension;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use jiff::{SignedDuration, Timestamp};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use solstone_core_brain::{begin_refresh, finish_refresh};
use solstone_core_convey_http::window_catalog::{ENGLISH, text};
use solstone_core_convey_shell::{
    AccessClientHandle, AccessSnapshot, ConfidentialAccess, ConfidentialPoll,
    ConfidentialRuntimeOverride, PollOutcome, router,
};
use solstone_core_sol_link::ca::generate_ca;
use solstone_core_time::utc_rfc3339;
use tower::ServiceExt;

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(phase: &str) -> Self {
        let serial = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "solstone-thinking-{phase}-{}-{nanos}-{serial}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("journal creates");
        Self(path)
    }

    fn config(&self, value: Value) {
        fs::create_dir_all(self.0.join("config")).expect("config directory creates");
        fs::write(
            self.0.join("config/journal.json"),
            format!(
                "{}\n",
                serde_json::to_string_pretty(&value).expect("config serializes")
            ),
        )
        .expect("config writes");
    }

    fn corrupt_config(&self) {
        fs::create_dir_all(self.0.join("config")).expect("config directory creates");
        fs::write(
            self.0.join("config/journal.json"),
            br#"{"setup": {"completed_at": 17672256"#,
        )
        .expect("corrupt config writes");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Refusal sentences reworded after the frozen capture: (captured, current).
const AUDIO_DEFERRAL: &str = "transcription is waiting. nothing is sent until your journal verifies the service. your audio stays on your device and is transcribed later, after the check passes.";

const REFUSAL_REWRITES: [(&str, &str); 6] = [
    (
        "confidential lane activation must use the confidential enable flow.",
        "confidential processing isn't on yet. turn it on first.",
    ),
    (
        "clear your endpoint URL first to run the bundled local model.",
        "clear your own endpoint first to run the bundled local model.",
    ),
    (
        "turn off confidential processing first, then clear your local endpoint.",
        "turn off confidential processing first, then clear your own endpoint.",
    ),
    // The owner's ChatGPT plan joined the BYO providers after the capture.
    (
        "No BYO provider selected. Must be one of: anthropic, google, local, openai",
        "No BYO provider selected. Must be one of: anthropic, chatgpt, google, local, or openai",
    ),
    (
        "Invalid provider for BYO lane. Must be one of: anthropic, google, local, openai",
        "Invalid provider for BYO lane. Must be one of: anthropic, chatgpt, google, local, or openai",
    ),
    (
        "model is only valid with cloud BYO providers: anthropic, google, openai.",
        "model is only valid with cloud BYO providers: anthropic, chatgpt, google, openai.",
    ),
];

fn corpus() -> Value {
    let mut corpus: Value = serde_json::from_str(include_str!(
        "../../../fixtures/convey_thinking_corpus.json"
    ))
    .expect("thinking corpus parses");
    // The generators route renders the talent registry, which owns each talent's
    // title, description and presence. No phase config sets `talent_overrides`;
    // one that does needs this projection to pass it.
    let talents = solstone_core_thinking::generators::generators(&Map::new())
        .expect("talent registry renders");
    let audio_on = text(
        ENGLISH,
        "journal.window.thinking.copy.what.leaves.your.device.the.text",
    );
    let audio_off = text(
        ENGLISH,
        "journal.window.thinking.copy.what.leaves.your.device.the.text.variant2",
    );
    assert!(!audio_on.trim().is_empty() && !audio_off.trim().is_empty());
    assert_ne!(audio_on, audio_off);
    // Talent lists come from the live registry (below). Otherwise project
    // only retired surfaces onto the frozen reference responses: the
    // built-in cloud model catalog with its picker copy (owners now type the
    // model id). One refusal contract moved on purpose: a state refusal carries
    // its owner words in `error`, the only field the page shows, and the generic
    // save failure carries its next step there too. Shared lane descriptions
    // and audio disclosures use current copy. Other copy, provider state, and refusal
    // contracts remain captured pins.
    for cases in corpus["phases"]
        .as_object_mut()
        .expect("phases")
        .values_mut()
    {
        for case in cases.as_array_mut().expect("phase cases") {
            let mut projected = false;
            // The frozen corpus was recorded on Linux. Mac's bundled MLX
            // model has a different memory requirement and pinned download.
            // Keep all other fields pinned, including readiness and refusals.
            #[cfg(target_os = "macos")]
            if case["status"] == 200 {
                let model_bytes = solstone_core_local::install::pins::MLX_QWEN_PINS
                    .iter()
                    .map(|pin| pin.size)
                    .sum::<u64>();
                if case["path"] == "/app/thinking/api/local/availability" {
                    case["json"]["min_ram_gb"] = json!(16);
                    case["json"]["download_bytes"] = json!(model_bytes);
                    case["body_sha256_basis"] = json!("normalized-json");
                    projected = true;
                }
                if case["path"] == "/app/thinking/api/local/models"
                    && let Some(models) = case["json"].as_array_mut()
                {
                    for model in models {
                        assert_eq!(model["name"], solstone_core_thinking::local::DEFAULT_MODEL);
                        model["min_ram_gb"] = json!(16);
                        model["size_bytes"] = json!(model_bytes);
                    }
                    case["body_sha256_basis"] = json!("normalized-json");
                    projected = true;
                }
            }
            if case["path"] == "/app/thinking/api/local/bootstrap/status"
                && case["json"]["install_state"] == "idle"
            {
                case["json"]["revision"] = json!(0);
                case["json"]["error_code"] = Value::Null;
                case["body_sha256_basis"] = json!("normalized-json");
                projected = true;
            }
            if case["path"] == "/app/thinking/api/providers/local/status"
                && case["json"].get("generate_ready").is_some()
            {
                // The retired readiness field was removed from this reference.
                // Compare every surviving JSON field rather than its old bytes.
                case["body_sha256_basis"] = json!("normalized-json");
                projected = true;
            }
            // Readiness now reports the Generate component alone. Preserve every
            // other field from the frozen response, including failures and ages.
            for pointer in ["/json/brain/components", "/json/providers/brain/components"] {
                if let Some(components) = case.pointer_mut(pointer).and_then(Value::as_object_mut) {
                    projected |= components.remove("cogitate").is_some();
                }
            }
            if let Some(fields) = case
                .get_mut("normalized_fields")
                .and_then(Value::as_object_mut)
            {
                fields.remove("brain.components.cogitate.observed_at");
                fields.remove("providers.brain.components.cogitate.observed_at");
            }
            for pointer in ["/json", "/json/providers"] {
                if let Some(object) = case.pointer_mut(pointer).and_then(Value::as_object_mut) {
                    projected |= object.remove("model_tiers").is_some();
                    // Captured journals had no local install status. The live
                    // payload now carries its observed revision and cause.
                    if let Some(local) = object.get_mut("local").and_then(Value::as_object_mut) {
                        assert_eq!(local["install_state"], "idle");
                        local.insert("revision".into(), json!(0));
                        local.insert("error_code".into(), Value::Null);
                        projected = true;
                    }
                    // The owner's thinking choice joined the providers payload beside
                    // `byo_models`; every captured journal had none, so it reads off.
                    if object.contains_key("byo_models") {
                        object.insert("byo_thinking_budget".into(), json!(0));
                        projected = true;
                    }
                }
            }
            if case["path"] == "/app/thinking/api/state"
                && let Some(object) = case.get_mut("json").and_then(Value::as_object_mut)
                && object.contains_key("providers")
            {
                object.insert("saved_lane".into(), Value::Null);
                projected = true;
            }
            if let Some(setup) = case
                .pointer_mut("/json/copy/byo_setup")
                .and_then(Value::as_object_mut)
            {
                project_byo_setup_copy(setup);
                projected = true;
            }
            // "how it works" moved inside the confidential card's sentence and
            // dropped the arrow that now belongs only to the card's action.
            if let Some(confidential) = case
                .pointer_mut("/json/copy/confidential")
                .and_then(Value::as_object_mut)
            {
                confidential.insert("more_label".into(), json!("how it works"));
                let setup = confidential.get_mut("setup").expect("confidential setup");
                setup["trust_beats"]["egress_audio_on"] = json!(audio_on);
                setup["trust_beats"]["egress_audio_off"] = json!(audio_off);
                // A held transcription is picked up by a later pass, not the
                // moment the check passes.
                if let Some(audio) = confidential.get_mut("audio").and_then(Value::as_object_mut) {
                    audio.insert("deferral".into(), json!(AUDIO_DEFERRAL));
                }
                // A journal with no hardware check says so in place of turning
                // it on; that line joined the copy after the capture.
                if let Some(states) = confidential
                    .get_mut("attestation_states")
                    .and_then(Value::as_object_mut)
                {
                    states.insert(
                        "not_on_platform".into(),
                        json!(
                            "confidential processing isn't available yet where your journal lives."
                        ),
                    );
                }
                projected = true;
            }
            // The owner's ChatGPT plan joined the thinking choices after the
            // capture. No captured journal had signed in, so it reads not ready.
            if project_chatgpt_choice(&mut case["json"]) {
                case["body_sha256_basis"] = json!("normalized-json");
                projected = true;
            }
            // The pair-a-device invitation joined the copy after the capture;
            // shared lane descriptions also supersede their captured words.
            if let Some(copy) = case
                .pointer_mut("/json/copy")
                .and_then(Value::as_object_mut)
            {
                let live =
                    serde_json::to_value(solstone_core_thinking_copy::thinking_copy_payload())
                        .expect("copy serializes");
                copy.insert("devices_invite".into(), live["devices_invite"].clone());
                copy.insert("lanes".into(), live["lanes"].clone());
                projected = true;
            }
            if let Some(labels) = case
                .pointer_mut("/json/copy/provider_labels")
                .and_then(Value::as_object_mut)
            {
                let live =
                    serde_json::to_value(solstone_core_thinking_copy::thinking_copy_payload())
                        .expect("copy serializes");
                labels.insert("chatgpt".into(), live["provider_labels"]["chatgpt"].clone());
                projected = true;
            }
            // Refusals reworded on purpose after the capture, in both fields.
            for (captured, current) in REFUSAL_REWRITES {
                for field in ["error", "detail"] {
                    if case["json"][field] == *captured {
                        case["json"][field] = json!(current);
                        case["body_sha256_basis"] = json!("normalized-json");
                        projected = true;
                    }
                }
            }
            let generic_status_error = solstone_core_convey_http::window_catalog::text(
                solstone_core_convey_http::window_catalog::ENGLISH,
                "journal.window.thinking.error.status.generic",
            );
            for field in ["error", "detail"] {
                if case["json"][field]
                    == "something went wrong - try again, and if it persists, check the health dashboard"
                {
                    case["json"][field] = json!(generic_status_error);
                    case["body_sha256_basis"] = json!("normalized-json");
                    projected = true;
                }
            }
            if case.pointer("/json/reason_code").and_then(Value::as_str)
                == Some("invalid_config_value")
                && case["json"]["detail"] == "endpoint_url must be an http or https URL with a host"
            {
                case["json"]["error"] =
                    json!("that URL needs to start with http:// or https:// and name a host.");
                case["body_sha256_basis"] = json!("normalized-json");
                projected = true;
            }
            if case.pointer("/json/reason_code").and_then(Value::as_str)
                == Some("settings_operation_failed")
                && case["json"]["error"] == "those settings couldn't be saved."
            {
                case["json"]["error"] = json!(solstone_core_convey_http::window_catalog::text(
                    solstone_core_convey_http::window_catalog::ENGLISH,
                    "journal.window.thinking.error.status.save",
                ));
                case["body_sha256_basis"] = json!("normalized-json");
                projected = true;
            }
            if case.pointer("/json/reason_code").and_then(Value::as_str)
                == Some("invalid_operation_for_state")
            {
                let refusal = case["json"]["detail"].clone();
                case["json"]["error"] = refusal;
                case["body_sha256_basis"] = json!("normalized-json");
                projected = true;
            }
            // Local installs now carry an admission warning (null when none) and
            // the model label dropped its memory figure. Both changed on purpose.
            if project_install_admission_warning(&mut case["json"]) {
                case["body_sha256_basis"] = json!("normalized-json");
                projected = true;
            }
            if case["path"] == "/app/thinking/api/local/models"
                && let Some(models) = case["json"].as_array_mut()
            {
                for model in models {
                    if model["label"] == "qwen 3.5 4B VLM \u{2014} 8 GB" {
                        model["label"] = json!("qwen 3.5 4B VLM");
                    }
                }
                case["body_sha256_basis"] = json!("normalized-json");
                projected = true;
            }
            if project_install_provider_command(&mut case["json"]) {
                case["body_sha256_basis"] = json!("normalized-json");
                projected = true;
            }
            // Talents come from the live registry, so renaming or adding one
            // does not drift this reference. Each keeps its recorded fields.
            if case["method"] == "GET"
                && case["path"] == "/app/thinking/api/generators"
                && case["status"] == 200
            {
                for schedule in ["segment", "daily"] {
                    let field_names = |item: &Value| {
                        item.as_object()
                            .expect("talent")
                            .keys()
                            .cloned()
                            .collect::<std::collections::BTreeSet<_>>()
                    };
                    let recorded = field_names(&case["json"][schedule][0]);
                    let live = talents[schedule].as_array().expect("schedule talents");
                    assert!(!live.is_empty(), "{schedule} talents");
                    for talent in live {
                        assert_eq!(field_names(talent), recorded, "{schedule} talent fields");
                    }
                    case["json"][schedule] = talents[schedule].clone();
                }
                case["body_sha256_basis"] = json!("normalized-json");
                projected = true;
            }
            if projected {
                assert_eq!(case["body_sha256_basis"], "normalized-json");
                case["body_sha256"] = json!(sha256(canonical_json(&case["json"]).as_bytes()));
            }
        }
    }
    corpus
}

fn project_install_admission_warning(value: &mut Value) -> bool {
    match value {
        Value::Object(fields) => {
            let mut projected = false;
            if fields.contains_key("install_state") && !fields.contains_key("admission_warning") {
                fields.insert("admission_warning".into(), Value::Null);
                projected = true;
            }
            for child in fields.values_mut() {
                projected |= project_install_admission_warning(child);
            }
            projected
        }
        Value::Array(items) => items.iter_mut().fold(false, |projected, item| {
            project_install_admission_warning(item) | projected
        }),
        _ => false,
    }
}

fn project_install_provider_command(value: &mut Value) -> bool {
    match value {
        Value::String(text) if text == "run `journal install-provider local`" => {
            *text = "run `solstone journal install-provider local`".to_owned();
            true
        }
        Value::Object(object) => {
            let mut changed = false;
            for child in object.values_mut() {
                changed |= project_install_provider_command(child);
            }
            changed
        }
        Value::Array(items) => {
            let mut changed = false;
            for child in items.iter_mut() {
                changed |= project_install_provider_command(child);
            }
            changed
        }
        _ => false,
    }
}

fn project_chatgpt_choice(value: &mut Value) -> bool {
    let mut projected = false;
    match value {
        Value::Object(object) => {
            if let Some(labels) = object
                .get_mut("provider_labels")
                .and_then(Value::as_object_mut)
                && labels.contains_key("anthropic")
                && !labels.contains_key("chatgpt")
            {
                labels.insert("chatgpt".into(), json!("ChatGPT"));
                projected = true;
            }
            if let Some(status) = object
                .get_mut("provider_status")
                .and_then(Value::as_object_mut)
                && status.contains_key("anthropic")
                && !status.contains_key("chatgpt")
            {
                status.insert(
                    "chatgpt".into(),
                    json!({
                        "configured": false,
                        "generate_ready": false,
                        "issues": ["sign in to ChatGPT required"],
                        "provider": "chatgpt",
                    }),
                );
                projected = true;
            }
            if let Some(providers) = object.get_mut("providers").and_then(Value::as_array_mut)
                && providers
                    .iter()
                    .any(|provider| provider["name"] == "anthropic")
                && !providers
                    .iter()
                    .any(|provider| provider["name"] == "chatgpt")
                && let Some(local) = providers
                    .iter()
                    .position(|provider| provider["name"] == "local")
            {
                providers.insert(
                    local,
                    json!({"env_key": "", "label": "ChatGPT", "name": "chatgpt"}),
                );
                projected = true;
            }
            for child in object.values_mut() {
                projected |= project_chatgpt_choice(child);
            }
        }
        Value::Array(items) => {
            for item in items {
                projected |= project_chatgpt_choice(item);
            }
        }
        _ => {}
    }
    projected
}

fn project_byo_setup_copy(setup: &mut Map<String, Value>) {
    for retired in [
        "tier_blurb_top",
        "tier_blurb_mid",
        "tier_blurb_lite",
        "tier_tag_suggested",
        "tier_tag_current",
        "custom_toggle",
        "custom_label",
        "custom_check",
        "custom_checking",
        "custom_ok",
    ] {
        setup.remove(retired);
    }
    for (key, value) in [
        ("model_heading", "which model should your key use?"),
        (
            "model_sub",
            "type the model id exactly as {provider} lists it. your journal checks it with {provider} before saving, and you can change it anytime.",
        ),
        ("model_label", "model id"),
        ("model_save", "use this model"),
        ("model_save_restore", "remember this model"),
        (
            "custom_not_found",
            "{provider} doesn't offer \"{model}\" to this key. check the spelling, or try another model id.",
        ),
    ] {
        setup.insert(key.into(), json!(value));
    }
    // Copy added after the capture comes from the copy crate itself, so the
    // corpus checks it reaches the payload without pinning its words.
    let live = serde_json::to_value(solstone_core_thinking_copy::thinking_copy_payload())
        .expect("copy serializes");
    for key in [
        "intro",
        "chooser_key",
        "key_sub",
        "chatgpt",
        "openai_card",
        "tuning",
        "endpoint_image_checking",
        "endpoint_image_not_read",
        "endpoint_schema_not_followed",
        "endpoint_image_unchecked",
        "endpoint_reason_unreachable",
        "endpoint_reason_timeout",
        "endpoint_reason_busy",
        "endpoint_reason_key",
        "endpoint_reason_rejected",
        "endpoint_reason_unusable",
        "endpoint_reason_other",
    ] {
        setup.insert(key.into(), live["byo_setup"][key].clone());
    }
}

fn confidential() -> Value {
    json!({
        "endpoint_url": "https://spp.example.invalid/v1",
        "served_model_id": "served-model",
        "credential_fingerprint_sha256": sha256(b"corpus-confidential-credential"),
        "prior_active": {"provider": "openai", "model": "gpt-5"},
    })
}

fn write_link_ca(journal: &Path) {
    let ca = generate_ca().expect("test CA generates");
    let directory = journal.join("link/ca");
    fs::create_dir_all(&directory).expect("CA directory creates");
    fs::write(directory.join("cert.pem"), ca.certificate_pem()).expect("certificate writes");
    fs::write(directory.join("private.pem"), ca.private_key_pem()).expect("private key writes");
}

fn write_link_state(journal: &Path, instance_id: &str) {
    let directory = journal.join("link");
    fs::create_dir_all(&directory).expect("link directory creates");
    fs::write(
        directory.join("state.json"),
        serde_json::to_vec_pretty(&json!({
            "instance_id": instance_id,
            "home_label": "solstone",
        }))
        .expect("link state serializes"),
    )
    .expect("link state writes");
}

fn write_committed_link(journal: &Path) -> String {
    let ca = generate_ca().expect("test CA generates");
    let directory = journal.join("link/ca");
    fs::create_dir_all(&directory).expect("CA directory creates");
    fs::write(directory.join("cert.pem"), ca.certificate_pem()).expect("certificate writes");
    fs::write(directory.join("private.pem"), ca.private_key_pem()).expect("private key writes");
    let instance_id = solstone_core_sol_link::ca::jid_from_spki(ca.spki_der()).expect("jid");
    write_link_state(journal, &instance_id);
    instance_id
}

fn link_snapshot(journal: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn collect(root: &Path, directory: &Path, entries: &mut Vec<(PathBuf, Vec<u8>)>) {
        let Ok(children) = fs::read_dir(directory) else {
            return;
        };
        for child in children {
            let child = child.expect("link entry reads");
            let path = child.path();
            if path.is_dir() {
                collect(root, &path, entries);
            } else if path.file_name().is_some_and(|name| name == "identity.lock") {
                // The identity lock is coordination, not identity: taking it leaves an empty file.
            } else {
                entries.push((
                    path.strip_prefix(root)
                        .expect("link-relative path")
                        .to_owned(),
                    fs::read(&path).expect("link file reads"),
                ));
            }
        }
    }

    let root = journal.join("link");
    let mut entries = Vec::new();
    collect(&root, &root, &mut entries);
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    entries
}

fn write_runtime_health(journal: &Path, revision: u64, phase: &str, reason_code: Value) {
    let directory = journal.join("health/providers/runtime");
    fs::create_dir_all(&directory).expect("runtime directory creates");
    fs::write(
        directory.join("local.json"),
        serde_json::to_vec(&json!({
            "schema_version": 1,
            "provider": "local",
            "revision": revision,
            "phase": phase,
            "reason_code": reason_code,
            "detail": {},
            "desired_fingerprint_sha256": "desired-fingerprint",
            "incarnation": null,
            "generation": 0,
            "attempt": 0,
            "process": null,
            "updated_at": null,
            "display_deadline_at": null,
            "owner": null,
        }))
        .expect("health record serializes"),
    )
    .expect("health record writes");
}

fn write_runtime_retry(journal: &Path, revision: u64) {
    let directory = journal.join("health/providers/runtime");
    fs::create_dir_all(&directory).expect("runtime directory creates");
    fs::write(
        directory.join("local.retry-token.json"),
        serde_json::to_vec(&json!({
            "schema_version": 1,
            "revision": revision,
            "token_id": "requested-token",
            "desired_fingerprint_sha256": "desired-fingerprint",
            "requested_at": "2026-01-01T00:00:00+00:00",
            "reason_code": "retry-token-requested",
            "owner": {},
        }))
        .expect("retry record serializes"),
    )
    .expect("retry record writes");
}

struct ParkedPoll {
    started: Sender<()>,
    release: Mutex<Receiver<()>>,
}

impl ConfidentialPoll for ParkedPoll {
    fn poll(&self, _base_url: &str, _nonce: &str) -> PollOutcome {
        self.started.send(()).expect("test observes poll");
        self.release
            .lock()
            .expect("release lock")
            .recv()
            .expect("test releases poll");
        PollOutcome::EarlyAccess
    }
}

struct PanicPoll;

impl ConfidentialPoll for PanicPoll {
    fn poll(&self, _base_url: &str, _nonce: &str) -> PollOutcome {
        panic!("test poll panic")
    }
}

struct EarlyAccessPoll;

impl ConfidentialPoll for EarlyAccessPoll {
    fn poll(&self, _base_url: &str, _nonce: &str) -> PollOutcome {
        PollOutcome::EarlyAccess
    }
}

struct SuccessPoll {
    payload: Map<String, Value>,
}

impl ConfidentialPoll for SuccessPoll {
    fn poll(&self, _base_url: &str, _nonce: &str) -> PollOutcome {
        PollOutcome::Success(self.payload.clone())
    }
}

struct ParkedSuccessPoll {
    started: Sender<()>,
    release: Mutex<Receiver<()>>,
    payload: Map<String, Value>,
}

impl ConfidentialPoll for ParkedSuccessPoll {
    fn poll(&self, _base_url: &str, _nonce: &str) -> PollOutcome {
        self.started.send(()).expect("test observes poll");
        self.release
            .lock()
            .expect("release lock")
            .recv()
            .expect("test releases poll");
        PollOutcome::Success(self.payload.clone())
    }
}

struct OfflineAccess;

impl ConfidentialAccess for OfflineAccess {
    fn fetch(&self, _portal_base: &str, _credential: &str) -> AccessSnapshot {
        AccessSnapshot::unknown()
    }
}

fn router_with_runtime(
    journal: PathBuf,
    portal_base_url: &str,
    poll: Arc<dyn ConfidentialPoll>,
) -> axum::Router {
    router(journal).layer(Extension(ConfidentialRuntimeOverride {
        portal_base_url: portal_base_url.to_owned(),
        poll,
        before_attempt: None,
        now: Arc::new(Instant::now),
        sleep: Arc::new(|_| ()),
        access: None,
    }))
}

fn router_with_runtime_override(
    journal: PathBuf,
    runtime_override: ConfidentialRuntimeOverride,
) -> axum::Router {
    router(journal).layer(Extension(runtime_override))
}

#[allow(dead_code)]
fn consent_identity_and_nonce(
    response: &(StatusCode, String, Option<String>, Vec<u8>),
) -> (String, String) {
    let body: Value = serde_json::from_slice(&response.3).expect("enable JSON");
    let url = body["operation"]["portal_url"]
        .as_str()
        .expect("consent URL");
    let query = url.split_once('?').expect("query params").1;
    let params: std::collections::BTreeMap<_, _> = query
        .split('&')
        .map(|p| p.split_once('=').expect("pair"))
        .collect();
    let instance = params["instance"].to_owned();
    let nonce = params["nonce"].to_owned();
    (instance, nonce)
}

async fn wait_for_operation_phase(app: axum::Router, phase: &str) -> Value {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        let response = request(app.clone(), "GET", "/app/thinking/api/providers").await;
        let body: Value = serde_json::from_slice(&response.3).expect("providers JSON");
        if body["active_lane"]["confidential_operation"]["phase"] == phase {
            return body;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "operation settles to {phase}: {body}"
        );
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
}

fn established(extra: Value) -> Value {
    let mut value = json!({"setup": {"completed_at": 1767225600}});
    value
        .as_object_mut()
        .expect("object")
        .extend(extra.as_object().expect("object").clone());
    value
}

fn journal_for_phase(phase: &str) -> TempDir {
    let root = TempDir::new(phase);
    let config = match phase {
        "unestablished" => return root,
        "corrupt" => {
            root.corrupt_config();
            return root;
        }
        "none" => established(json!({})),
        "bundled_local" => established(
            json!({"providers": {"active": {"provider": "local", "model": "local/qwen3.5-4b"}}}),
        ),
        "byo_cloud" => established(
            json!({"env": {"OPENAI_API_KEY": "sk-corpus-not-a-real-key"}, "providers": {"active": {"provider": "openai", "model": "gpt-5"}, "byo_models": {"openai": "gpt-5"}, "key_validation": {"openai": {"valid": true, "timestamp": "2026-01-01T00:00:00+00:00"}}}}),
        ),
        "byo_endpoint" => established(
            json!({"providers": {"active": {"provider": "local", "model": "served-model"}, "local": {"endpoint_url": "http://127.0.0.1:1/v1", "served_model_id": "served-model", "credential": "corpus-credential"}}}),
        ),
        "confidential_inactive" => established(
            json!({"env": {"OPENAI_API_KEY": "sk-corpus-not-a-real-key"}, "providers": {"active": {"provider": "openai", "model": "gpt-5"}, "local": {"endpoint_url": "https://spp.example.invalid/v1", "served_model_id": "served-model", "credential": "corpus-confidential-credential"}}, "services": {"confidential": confidential()}}),
        ),
        "confidential" => established(
            json!({"providers": {"active": {"provider": "local", "model": "served-model"}, "local": {"endpoint_url": "https://spp.example.invalid/v1", "served_model_id": "served-model", "credential": "corpus-confidential-credential"}}, "services": {"confidential": confidential()}}),
        ),
        _ => panic!("unknown phase {phase}"),
    };
    root.config(config);
    if phase == "none" {
        assert!(
            solstone_core_thinking::read_config(&root.0)
                .expect("none config reads")
                .get("providers")
                .is_none()
        );
    }
    if phase != "none" {
        seed_brain(&root.0, phase);
    }
    root
}

fn seed_brain(journal: &Path, phase: &str) {
    let now = Timestamp::now();
    let expires = now + SignedDuration::from_hours(24);
    let component =
        json!({"status":"ok","observed_at":utc_rfc3339(now),"expires_at":utc_rfc3339(expires)});
    let bundled_runtime = (phase == "bundled_local").then(|| "c".repeat(64));
    let permit = begin_refresh(journal, now, None, None, false, bundled_runtime.clone())
        .expect("brain refresh begins")
        .unwrap_or_else(|| panic!("{phase} configured brain produces a permit"));
    finish_refresh(
        journal,
        permit,
        json!({"configuration": component, "lane_prerequisites": component, "generate": component}),
        now,
        bundled_runtime,
    )
    .expect("brain refresh finishes");
}

async fn request(
    app: axum::Router,
    method: &str,
    path: &str,
) -> (StatusCode, String, Option<String>, Vec<u8>) {
    request_with_body(app, method, path, None).await
}

async fn request_with_body(
    app: axum::Router,
    method: &str,
    path: &str,
    request_json: Option<&Value>,
) -> (StatusCode, String, Option<String>, Vec<u8>) {
    let mut builder = Request::builder()
        .method(Method::from_bytes(method.as_bytes()).expect("method parses"))
        .uri(path);
    let body = match request_json {
        Some(value) => {
            builder = builder.header(header::CONTENT_TYPE, "application/json");
            Body::from(serde_json::to_vec(value).expect("request body serializes"))
        }
        None => Body::empty(),
    };
    let response = app
        .oneshot(builder.body(body).expect("request builds"))
        .await
        .expect("router responds");
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .expect("content type present")
        .to_str()
        .expect("content type text")
        .to_owned();
    let location = response
        .headers()
        .get(header::LOCATION)
        .map(|value| value.to_str().expect("location text").to_owned());
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body reads")
        .to_vec();
    (status, content_type, location, body)
}

/// `native_deviations[0]` is shaped like eight corpus vectors, one per phase:
/// bodyless `PUT /api/generators`. The corrupt and unestablished vectors are
/// preempted by the session gate; exactly six established vectors reach this
/// native assertion. The reference crashes its handler while parsing a
/// bodyless request and returns a generic 500, while native deliberately
/// returns the standard typed 400 refusal used by sibling write routes.
fn is_generators_missing_body_deviation(phase: &str, case: &Value) -> bool {
    is_established_phase(phase)
        && case["method"] == "PUT"
        && case["path"] == "/app/thinking/api/generators"
        && case.get("request_json").is_none()
}

fn runtime_status_deviation_path(_phase: &str, case: &Value) -> Option<&'static str> {
    if case
        .pointer("/json/providers/local_runtime/status")
        .and_then(Value::as_str)
        == Some("ok")
    {
        Some("providers.local_runtime.status")
    } else if case
        .pointer("/json/local_runtime/status")
        .and_then(Value::as_str)
        == Some("ok")
    {
        Some("local_runtime.status")
    } else {
        None
    }
}

fn assert_generators_missing_body_deviation(
    response: &(StatusCode, String, Option<String>, Vec<u8>),
) {
    assert_eq!(response.0, StatusCode::BAD_REQUEST);
    assert_eq!(response.1, "application/json");
    assert_eq!(response.2, None);
    let actual: Value = serde_json::from_slice(&response.3).expect("deviation envelope is JSON");
    assert_eq!(
        actual,
        json!({
            "error": "that request had no data in it.",
            "reason_code": "missing_request_body",
            "detail": "No data provided",
        })
    );
}

fn replay_full_recorded_case(
    phase: &str,
    index: usize,
    journal: &Path,
    case: &Value,
    response: &(StatusCode, String, Option<String>, Vec<u8>),
) -> (usize, bool, bool) {
    // The corpus was recorded on Linux. A mac and windows name the thinking page's
    // install button where Linux names the command: a mac has no `journal` on its
    // PATH, and windows documents local setup on the thinking page.
    // As it appears inside a JSON body.
    #[cfg(any(target_os = "macos", windows))]
    const MAC_LOCAL_INSTALL_ISSUE: &str = r#"choose \"install local model\" on the thinking page"#;
    #[cfg(any(target_os = "macos", windows))]
    let mac_response;
    #[cfg(any(target_os = "macos", windows))]
    let response = match std::str::from_utf8(&response.3) {
        Ok(text) if text.contains(MAC_LOCAL_INSTALL_ISSUE) => {
            mac_response = (
                response.0,
                response.1.clone(),
                response.2.clone(),
                text.replace(
                    MAC_LOCAL_INSTALL_ISSUE,
                    "run `solstone journal install-provider local`",
                )
                .into_bytes(),
            );
            &mac_response
        }
        _ => response,
    };
    let path = case["path"].as_str().expect("path");
    assert_eq!(
        response.0.as_u16(),
        case["status"].as_u64().expect("status") as u16,
        "{phase} {path} status: {}",
        String::from_utf8_lossy(&response.3)
    );
    assert_eq!(
        response.1,
        solstone_core_convey_shell::assets::served_type(
            path,
            response.0.as_u16(),
            case["content_type"].as_str().expect("content type")
        ),
        "{phase} {path} content type"
    );
    assert_eq!(
        response.2.as_deref(),
        case.get("location").and_then(Value::as_str),
        "{phase} {path} location"
    );
    // A record with no `body_sha256` is deliberately not body-asserted: served
    // frontend assets (html/js/css) keep their status, content-type and location
    // pins above and drop the whole-file digest. See the fixture's
    // corpus_maintenance note. `superseded_presentation_asset` below is the
    // stronger form of the same idea -- compare against the asset on disk.
    if case.get("body_sha256").and_then(Value::as_str).is_none() {
        return (
            body_arm(case),
            false,
            runtime_status_deviation_path(phase, case).is_some(),
        );
    }
    let mut normalized_response = None;
    let actual_hash = match (
        case["body_sha256_basis"].as_str(),
        case.get("body_normalized"),
    ) {
        (Some("raw-body"), None) => {
            // the capability answer is this computer's and is not part of the captured corpus.
            if case["path"] == "/app/thinking/api/state"
                && let Ok(mut value) = serde_json::from_slice::<Value>(&response.3)
                && let Some(map) = value.as_object_mut()
                && map.remove("local_capability").is_some()
            {
                map.remove("pressure");
                // the journal-language switch postdates the captured corpus.
                map.remove("output_language");
                remove_access_checking(map);
                remove_host_capabilities(map);
                remove_confidential_fallback(map);
                sha256(canonical_json(&value).as_bytes())
            } else {
                sha256(&response.3)
            }
        }
        (Some("raw-body"), Some(_)) => {
            // the capability answer is this computer's and is not part of the captured corpus.
            if case["path"] == "/app/thinking/api/state"
                && let Ok(mut value) = serde_json::from_slice::<Value>(&response.3)
                && let Some(map) = value.as_object_mut()
                && map.remove("local_capability").is_some()
            {
                map.remove("pressure");
                // the journal-language switch postdates the captured corpus.
                map.remove("output_language");
                remove_access_checking(map);
                remove_host_capabilities(map);
                remove_confidential_fallback(map);
                sha256(canonical_json(&value).as_bytes())
            } else {
                sha256(
                    String::from_utf8(response.3.clone())
                        .expect("normalized body is text")
                        .replace(&journal.display().to_string(), "<JOURNAL_ROOT>")
                        .as_bytes(),
                )
            }
        }
        (Some("normalized-json"), _) => {
            let mut value: Value =
                serde_json::from_slice(&response.3).expect("normalized response is JSON");
            // the capability answer is this computer's and is not part of the captured corpus.
            if case["path"] == "/app/thinking/api/state"
                && let Some(map) = value.as_object_mut()
            {
                map.remove("local_capability");
                map.remove("pressure");
                // the journal-language switch postdates the captured corpus.
                map.remove("output_language");
                remove_access_checking(map);
                remove_host_capabilities(map);
            }
            if let Some(map) = value.as_object_mut() {
                remove_confidential_fallback(map);
            }
            for (path, kind) in case
                .get("normalized_fields")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
            {
                set_path(&mut value, path, placeholder(kind.as_str().expect("kind")));
            }
            #[cfg(target_os = "macos")]
            if case
                .pointer("/json/providers/local_backend")
                .and_then(Value::as_str)
                == Some("local")
                && value
                    .pointer("/providers/local_backend")
                    .and_then(Value::as_str)
                    == Some("metal")
            {
                set_path(&mut value, "providers.local_backend", "local");
            }
            let runtime_status_deviation = runtime_status_deviation_path(phase, case);
            if let Some(path) = runtime_status_deviation {
                let actual_status = if path == "providers.local_runtime.status" {
                    &value["providers"]["local_runtime"]["status"]
                } else {
                    &value["local_runtime"]["status"]
                };
                let reference_status = if path == "providers.local_runtime.status" {
                    &case["json"]["providers"]["local_runtime"]["status"]
                } else {
                    &case["json"]["local_runtime"]["status"]
                };
                assert_eq!(
                    actual_status.as_str(),
                    Some("blocked"),
                    "{phase} {path} native status"
                );
                assert_eq!(
                    reference_status.as_str(),
                    Some("ok"),
                    "{phase} {path} reference status"
                );
                set_path(&mut value, path, "ok");
            }
            let hash = sha256(canonical_json(&value).as_bytes());
            normalized_response = Some(value);
            hash
        }
        other => panic!("unknown body arm {other:?}"),
    };
    if actual_hash != case["body_sha256"].as_str().expect("body hash") {
        if runtime_status_deviation_path(phase, case).is_some()
            && let Some(actual) = normalized_response.as_ref()
        {
            assert_eq!(actual, &case["json"], "{phase} {path} normalized JSON");
            return (body_arm(case), false, true);
        }
        // Compare a recorded error envelope by its exact decoded fields.
        // Native and reference serialization differ in key order and trailing
        // newline. Select this bucket by the closed envelope shape, rather than
        // a case's position, so removing a retired request cannot shift the
        // assertion onto a different response. Other cases remain byte-pinned.
        if is_established_error_envelope_case(phase, case)
            && let Some(expected) = case.get("json")
            && let Ok(mut actual) = serde_json::from_slice::<Value>(&response.3)
        {
            normalize_journal_root(&mut actual, &journal.display().to_string());
            assert_eq!(&actual, expected, "{phase} {path} envelope fields");
            return (body_arm(case), true, false);
        }
        if let Some(actual) = normalized_response {
            panic!(
                "{phase} {path} normalized JSON differs at {:?}",
                differing_paths(&actual, &case["json"], "")
            );
        }
    }
    assert_eq!(
        actual_hash,
        case["body_sha256"].as_str().expect("body hash"),
        "{phase} index {index} {path} body"
    );
    (
        body_arm(case),
        false,
        runtime_status_deviation_path(phase, case).is_some(),
    )
}

fn remove_host_capabilities(map: &mut serde_json::Map<String, Value>) {
    let capabilities = map.remove("host_capabilities").expect("native host facts");
    for field in [
        "bundled_local_thinking",
        "desktop_capture",
        "terminal_speech_setup",
        "same_computer_pairing",
    ] {
        assert!(capabilities[field].is_boolean(), "{field} is a host fact");
    }
}

fn assert_confidential_fallback_shape(fallback: &Value) {
    let object = fallback
        .as_object()
        .expect("confidential_fallback is an object");
    assert!(
        object["prior_provider"].is_null() || object["prior_provider"].is_string(),
        "prior_provider is null or string"
    );
    assert!(
        object["prior_local_endpoint_set"].is_boolean(),
        "prior_local_endpoint_set is a bool"
    );
    assert!(
        object["local_speech_available"].is_boolean(),
        "local_speech_available is a bool"
    );
}

/// Whether the subscription is being asked about again postdates the captured
/// corpus.
fn remove_access_checking(map: &mut serde_json::Map<String, Value>) {
    if let Some(access) = map.get_mut("access").and_then(Value::as_object_mut) {
        let checking = access.remove("checking");
        assert!(checking.is_some_and(|checking| checking.is_boolean()));
    }
}

fn remove_confidential_fallback(map: &mut serde_json::Map<String, Value>) {
    if let Some(fallback) = map.remove("confidential_fallback") {
        assert_confidential_fallback_shape(&fallback);
    }
    if let Some(providers) = map.get_mut("providers").and_then(Value::as_object_mut)
        && let Some(fallback) = providers.remove("confidential_fallback")
    {
        assert_confidential_fallback_shape(&fallback);
    }
}

fn superseded_presentation_asset(path: &str) -> Option<&'static [u8]> {
    match path {
        "/app/thinking/workspace" => Some(include_bytes!("../assets/thinking/workspace.html")),
        "/app/thinking/static/thinking.js" => {
            Some(include_bytes!("../assets/thinking/thinking.js"))
        }
        _ => None,
    }
}

fn assert_superseded_presentation_case(
    phase: &str,
    case: &Value,
    response: &(StatusCode, String, Option<String>, Vec<u8>),
    expected_asset: &[u8],
) {
    let path = case["path"].as_str().expect("path");
    assert_eq!(case["method"], "GET", "{phase} {path} fixture method");
    assert_eq!(case["status"], 200, "{phase} {path} fixture status");
    assert_eq!(response.0, StatusCode::OK, "{phase} {path} status");
    assert_eq!(
        response.1,
        solstone_core_convey_shell::assets::served_type(
            path,
            response.0.as_u16(),
            case["content_type"].as_str().expect("content type")
        ),
        "{phase} {path} content type"
    );
    assert_eq!(response.2, None, "{phase} {path} location");
    // References in the served bytes point at this build's hashed paths.
    assert_eq!(
        response.3,
        solstone_core_convey_shell::assets::served_from_source(expected_asset),
        "{phase} {path} native asset"
    );
}

fn is_established_phase(phase: &str) -> bool {
    matches!(
        phase,
        "none"
            | "bundled_local"
            | "byo_cloud"
            | "byo_endpoint"
            | "confidential_inactive"
            | "confidential"
    )
}

fn is_established_error_envelope_case(phase: &str, case: &Value) -> bool {
    is_established_phase(phase)
        && case["body_sha256_basis"] == "raw-body"
        && case["json"].as_object().is_some_and(|fields| {
            fields.len() == 3
                && ["error", "reason_code", "detail"]
                    .iter()
                    .all(|key| fields.contains_key(*key))
        })
}

const CORRUPT_API_ENVELOPE_PATHS: &[&str] = &[
    "/app/thinking/api/state",
    "/app/thinking/api/providers",
    "/app/thinking/api/providers?local_model=local/qwen3.5-4b",
    "/app/thinking/api/providers?local_model=nope",
    "/app/thinking/api/providers?local_model=",
    "/app/thinking/api/keys",
    "/app/thinking/api/providers/local/status",
    "/app/thinking/api/local/availability",
    "/app/thinking/api/local/availability?model=nope",
    "/app/thinking/api/local/bootstrap/status",
    "/app/thinking/api/local/bootstrap/status?model=nope",
    "/app/thinking/api/local/models",
    "/app/thinking/api/local/runtime",
    "/app/thinking/api/generators",
    "/app/thinking/api/keys/check",
    "/app/thinking/api/validate-model",
    "/app/thinking/api/local/endpoint",
    "/app/thinking/api/local/runtime/retry",
];

fn is_corrupt_api_envelope_case(phase: &str, case: &Value) -> bool {
    phase == "corrupt"
        && case["content_type"] == "application/json"
        && CORRUPT_API_ENVELOPE_PATHS.contains(&case["path"].as_str().expect("path"))
}

fn assert_corrupt_api_envelope_case(
    journal: &Path,
    case: &Value,
    response: &(StatusCode, String, Option<String>, Vec<u8>),
) {
    let path = case["path"].as_str().expect("path");
    assert_eq!(
        response.0,
        StatusCode::INTERNAL_SERVER_ERROR,
        "corrupt {path}"
    );
    assert_eq!(response.1, "application/json", "corrupt {path}");
    assert_eq!(response.2, None, "corrupt {path}");
    let mut actual: Value = serde_json::from_slice(&response.3).expect("corrupt envelope is JSON");
    normalize_journal_root(&mut actual, &journal.display().to_string());
    assert_eq!(actual, case["json"], "corrupt {path} envelope fields");
}

fn assert_no_slash_deviation(
    phase: &str,
    journal: &Path,
    response: &(StatusCode, String, Option<String>, Vec<u8>),
) {
    let (status, content_type, location, body) = response;
    match phase {
        "unestablished" => {
            assert_eq!(*status, StatusCode::FOUND);
            assert_eq!(content_type, "text/html; charset=utf-8");
            assert_eq!(location.as_deref(), Some("/init"));
            assert_eq!(
                body,
                b"<!doctype html>\n<html lang=en>\n<title>Redirecting...</title>\n<h1>Redirecting...</h1>\n<p>You should be redirected automatically to the target URL: <a href=\"/init\">/init</a>. If not, click the link.\n"
            );
        }
        "corrupt" => {
            assert_eq!(*status, StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(content_type, "text/plain; charset=utf-8");
            assert_eq!(location, &None);
            assert_eq!(
                body,
                &format!("your settings file at {}/config/journal.json couldn't be read. your settings were not changed. repair the file or restore config/journal.json from a backup, then try again.", journal.display()).into_bytes()
            );
        }
        other => panic!("unexpected no-slash deviation phase {other}"),
    }
}

fn normalize_journal_root(value: &mut Value, journal_root: &str) {
    match value {
        Value::String(text) => *text = text.replace(journal_root, "<JOURNAL_ROOT>"),
        Value::Array(values) => values
            .iter_mut()
            .for_each(|value| normalize_journal_root(value, journal_root)),
        Value::Object(fields) => fields
            .values_mut()
            .for_each(|value| normalize_journal_root(value, journal_root)),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

fn body_arm(case: &Value) -> usize {
    match (
        case["body_sha256_basis"].as_str(),
        case.get("body_normalized"),
    ) {
        (Some("raw-body"), None) => 0,
        (Some("raw-body"), Some(_)) => 1,
        (Some("normalized-json"), _) => 2,
        _ => unreachable!(),
    }
}

fn differing_paths(actual: &Value, expected: &Value, prefix: &str) -> Vec<String> {
    if actual == expected {
        return Vec::new();
    }
    match (actual, expected) {
        (Value::Object(actual), Value::Object(expected)) => actual
            .keys()
            .chain(expected.keys())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .flat_map(|key| {
                differing_paths(
                    actual.get(key).unwrap_or(&Value::Null),
                    expected.get(key).unwrap_or(&Value::Null),
                    &format!("{prefix}.{key}"),
                )
            })
            .collect(),
        _ => vec![prefix.to_owned()],
    }
}

fn set_path(value: &mut Value, path: &str, replacement: &str) {
    let mut current = value;
    let mut fields = path.split('.').peekable();
    while let Some(field) = fields.next() {
        if fields.peek().is_none() {
            current
                .as_object_mut()
                .expect("normalization object")
                .insert(field.to_owned(), Value::String(replacement.to_owned()));
            return;
        }
        current = current
            .as_object_mut()
            .expect("normalization object")
            .get_mut(field)
            .expect("normalization field");
    }
}

fn placeholder(kind: &str) -> &'static str {
    match kind {
        "capture-clock" => "<CAPTURE_CLOCK>",
        "host" => "<HOST_DEPENDENT>",
        "version" => "<VERSION>",
        other => panic!("unknown normalization kind {other}"),
    }
}
fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn canonical_json(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(value) => json_string(value),
        Value::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(canonical_json)
                .collect::<Vec<_>>()
                .join(",")
        ),
        Value::Object(values) => {
            let mut fields: Vec<_> = values.iter().collect();
            fields.sort_unstable_by(|left, right| left.0.cmp(right.0));
            format!(
                "{{{}}}",
                fields
                    .into_iter()
                    .map(|(key, value)| format!("{}:{}", json_string(key), canonical_json(value)))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
    }
}

fn json_string(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{1f}' || !character.is_ascii() => {
                let code = character as u32;
                if code <= 0xffff {
                    output.push_str(&format!("\\u{code:04x}"));
                } else {
                    let code = code - 0x1_0000;
                    output.push_str(&format!(
                        "\\u{:04x}\\u{:04x}",
                        0xd800 + (code >> 10),
                        0xdc00 + (code & 0x3ff)
                    ));
                }
            }
            character => output.push(character),
        }
    }
    output.push('"');
    output
}

fn assert_top_level_keys(body: &Value, mut expected: Vec<&str>) {
    let mut actual: Vec<_> = body
        .as_object()
        .expect("response is an object")
        .keys()
        .map(String::as_str)
        .collect();
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

/// Replays every fixture case against one journal per phase in the
/// generator's recorded order. Every recorded request body is sent.
/// The trailing `DELETE /api/local/endpoint` remains order-dependent.
/// The result has one arm per fixture record: byte pins, three documented native
/// deviations, corrupt semantic envelopes, and the explicit shared-envelope
/// serialization fallback remain mutually exclusive assertion buckets.
#[tokio::test]
async fn all_fixture_cases_replay_in_recorded_phase_order_with_bodies() {
    let corpus = corpus();
    let mut count = 0;
    let mut arms = [0; 3];
    let mut byte_pinned = 0;
    let mut corrupt_semantic = 0;
    let mut established_error_envelope_fallback = 0;
    let mut superseded_presentation = 0;
    let mut no_slash_deviations = 0;
    let mut generators_missing_body_deviation = 0;
    let mut runtime_status_deviations = 0;
    for phase in [
        "unestablished",
        "corrupt",
        "none",
        "bundled_local",
        "byo_cloud",
        "byo_endpoint",
        "confidential_inactive",
        "confidential",
    ] {
        let journal = journal_for_phase(phase);
        for (index, case) in corpus["phases"][phase]
            .as_array()
            .expect("phase cases")
            .iter()
            .enumerate()
        {
            let app = router(journal.0.clone())
                .layer(Extension(AccessClientHandle(Arc::new(OfflineAccess))));
            let response = request_with_body(
                app,
                case["method"].as_str().expect("method"),
                case["path"].as_str().expect("path"),
                case.get("request_json"),
            )
            .await;
            let arm = body_arm(case);
            if is_corrupt_api_envelope_case(phase, case) {
                assert_corrupt_api_envelope_case(&journal.0, case, &response);
                corrupt_semantic += 1;
            } else if case["path"] == "/app/thinking"
                && matches!(phase, "unestablished" | "corrupt")
            {
                assert_no_slash_deviation(phase, &journal.0, &response);
                no_slash_deviations += 1;
            } else if is_generators_missing_body_deviation(phase, case) {
                assert_generators_missing_body_deviation(&response);
                generators_missing_body_deviation += 1;
            } else if is_established_phase(phase)
                && let Some(expected_asset) =
                    superseded_presentation_asset(case["path"].as_str().expect("path"))
            {
                assert_superseded_presentation_case(phase, case, &response, expected_asset);
                superseded_presentation += 1;
            } else {
                let (replayed_arm, fallback, runtime_status_deviation) =
                    replay_full_recorded_case(phase, index, &journal.0, case, &response);
                assert_eq!(replayed_arm, arm, "{phase} index {index} arm");
                if fallback {
                    established_error_envelope_fallback += 1;
                } else if runtime_status_deviation {
                    runtime_status_deviations += 1;
                } else {
                    byte_pinned += 1;
                }
            }
            arms[arm] += 1;
            count += 1;
        }
    }
    assert!(count > 0);
    assert!(arms.iter().all(|count| *count > 0));
    // Every exercised response must enter exactly one assertion bucket.
    for covered in [
        byte_pinned,
        corrupt_semantic,
        established_error_envelope_fallback,
        superseded_presentation,
        no_slash_deviations,
        generators_missing_body_deviation,
        runtime_status_deviations,
    ] {
        assert!(covered > 0);
    }
    assert_eq!(
        byte_pinned
            + corrupt_semantic
            + established_error_envelope_fallback
            + superseded_presentation
            + no_slash_deviations
            + generators_missing_body_deviation
            + runtime_status_deviations,
        count
    );
}

#[test]
fn fixture_covers_each_body_arm_and_missing_generator_requests() {
    let corpus = corpus();
    let phases = corpus["phases"].as_object().expect("phase map");
    let mut arms = [0; 3];
    let mut count = 0;
    let mut generators_missing_body_vectors = 0;
    for (phase, cases) in phases {
        for case in cases.as_array().expect("phase cases") {
            arms[body_arm(case)] += 1;
            count += 1;
            if case["method"] == "PUT"
                && case["path"] == "/app/thinking/api/generators"
                && case.get("request_json").is_none()
            {
                generators_missing_body_vectors += 1;
            }
        }
        if is_established_phase(phase) {
            assert!(
                cases
                    .as_array()
                    .expect("phase cases")
                    .iter()
                    .any(|case| case["method"] != "GET"),
                "{phase} has mutating cases"
            );
        }
    }
    assert!(count > 0);
    assert!(arms.iter().all(|count| *count > 0));
    assert_eq!(arms.iter().sum::<usize>(), count);
    assert_eq!(generators_missing_body_vectors, phases.len());
}

#[tokio::test]
async fn copy_payload_round_trips_from_api_state() {
    let corpus = corpus();
    let journal = journal_for_phase("none");
    let response = request(router(journal.0.clone()), "GET", "/app/thinking/api/state").await;
    let actual: Value = serde_json::from_slice(&response.3).expect("state is JSON");
    let expected = corpus["phases"]["none"]
        .as_array()
        .expect("none cases")
        .iter()
        .find(|case| case["path"] == "/app/thinking/api/state")
        .expect("state case");
    assert_eq!(actual["copy"], expected["json"]["copy"]);
}

#[tokio::test]
async fn invalid_brain_record_degrades_the_brain_read_projections() {
    let journal = journal_for_phase("byo_cloud");
    let path = journal.0.join("health/brain.json");
    let mut invalid: Value = serde_json::from_slice(&fs::read(&path).expect("seed record reads"))
        .expect("seed record is JSON");
    invalid["fingerprint_sha256"] = Value::String("x".repeat(64));
    fs::write(
        &path,
        serde_json::to_vec(&invalid).expect("invalid record serializes"),
    )
    .expect("invalid record writes");
    for path in ["/app/thinking/api/state", "/app/thinking/api/providers"] {
        let response = request(router(journal.0.clone()), "GET", path).await;
        let body: Value = serde_json::from_slice(&response.3).expect("projection is JSON");
        let brain = if path.ends_with("state") {
            &body["providers"]["brain"]
        } else {
            &body["brain"]
        };
        assert_eq!(brain["state"], "unknown", "{path}");
        assert_eq!(brain["reason_code"], "brain_record_invalid", "{path}");
    }
    let response = request(
        router(journal.0.clone()),
        "GET",
        "/app/thinking/api/providers/local/status",
    )
    .await;
    let body: Value = serde_json::from_slice(&response.3).expect("local status is JSON");
    assert_eq!(body["generate_ready"], false);
}

#[tokio::test]
async fn post_keys_check_refusals_have_exact_top_level_keys() {
    let journal = journal_for_phase("none");
    for request_json in [
        None,
        Some(json!({"env_var":"OPENAI_API_KEY","value":""})),
        Some(json!({"env_var":"bogus","value":"x"})),
    ] {
        let response = request_with_body(
            router(journal.0.clone()),
            "POST",
            "/app/thinking/api/keys/check",
            request_json.as_ref(),
        )
        .await;
        assert_eq!(response.0, StatusCode::BAD_REQUEST);
        let body: Value = serde_json::from_slice(&response.3).expect("response is JSON");
        assert_top_level_keys(&body, vec!["detail", "error", "reason_code"]);
    }
}

#[tokio::test]
async fn post_validate_model_missing_key_has_exact_top_level_keys() {
    let journal = journal_for_phase("none");
    let response = request_with_body(
        router(journal.0.clone()),
        "POST",
        "/app/thinking/api/validate-model",
        Some(&json!({"provider":"openai","model":"gpt-5"})),
    )
    .await;
    assert_eq!(response.0, StatusCode::OK);
    let body: Value = serde_json::from_slice(&response.3).expect("response is JSON");
    assert_top_level_keys(&body, vec!["model", "provider", "reason_code", "valid"]);

    let response = request_with_body(
        router(journal.0.clone()),
        "POST",
        "/app/thinking/api/validate-model",
        Some(&json!({"provider":"local","model":"m"})),
    )
    .await;
    assert_eq!(response.0, StatusCode::BAD_REQUEST);
    let body: Value = serde_json::from_slice(&response.3).expect("response is JSON");
    assert_top_level_keys(&body, vec!["detail", "error", "reason_code"]);
}

#[tokio::test]
async fn post_local_bootstrap_byo_refusal_has_exact_top_level_keys() {
    let journal = TempDir::new("bootstrap-byo");
    journal.config(established(json!({
        "providers": {
            "local": {
                "endpoint_url": "http://127.0.0.1:1/v1",
                "served_model_id": "served-model"
            }
        }
    })));
    let response = request_with_body(
        router(journal.0.clone()),
        "POST",
        "/app/thinking/api/local/bootstrap",
        None,
    )
    .await;
    assert_eq!(response.0, StatusCode::BAD_REQUEST);
    let body: Value = serde_json::from_slice(&response.3).expect("response is JSON");
    assert_top_level_keys(&body, vec!["detail", "error", "reason_code"]);
}

#[tokio::test]
async fn post_local_runtime_retry_refusal_has_exact_top_level_keys() {
    let journal = journal_for_phase("none");
    let response = request_with_body(
        router(journal.0.clone()),
        "POST",
        "/app/thinking/api/local/runtime/retry",
        Some(&json!({"health_revision":1})),
    )
    .await;
    assert_eq!(response.0, StatusCode::BAD_REQUEST);
    let body: Value = serde_json::from_slice(&response.3).expect("response is JSON");
    assert_top_level_keys(&body, vec!["detail", "error", "reason_code"]);
}

#[tokio::test]
async fn post_brain_check_without_callosum_has_exact_top_level_keys() {
    let journal = journal_for_phase("none");
    let response = request_with_body(
        router(journal.0.clone()),
        "POST",
        "/app/thinking/api/brain/check",
        None,
    )
    .await;
    assert_eq!(response.0, StatusCode::OK);
    let body: Value = serde_json::from_slice(&response.3).expect("response is JSON");
    assert_top_level_keys(&body, vec!["brain", "error", "ok"]);
}

struct PanicValidator;
impl solstone_core_thinking::providers::ManagedKeyValidator for PanicValidator {
    fn validate(&self, _provider: &str, _key: &str) -> Result<Value, String> {
        panic!("managed-provider validation must be stubbed")
    }
}
struct FailureValidator;
impl solstone_core_thinking::providers::ManagedKeyValidator for FailureValidator {
    fn validate(&self, provider: &str, _key: &str) -> Result<Value, String> {
        Ok(
            json!({"valid":false,"reason_code":"provider_rejected","error":format!("{provider} rejected the key")}),
        )
    }
}

#[tokio::test]
async fn validate_keys_is_non_persisting_and_has_the_exact_contract_shape() {
    let zero = Map::new();
    assert_eq!(
        solstone_core_thinking::providers::validate_keys_with(&zero, &PanicValidator),
        json!({"key_validation":{}})
    );
    for env in [
        json!({"OPENAI_API_KEY":"one"}),
        json!({"GOOGLE_API_KEY":"one","OPENAI_API_KEY":"two","ANTHROPIC_API_KEY":"three"}),
    ] {
        let journal = TempDir::new("validate-keys");
        journal.config(established(json!({"env":env})));
        let before =
            fs::read(journal.0.join("config/journal.json")).expect("config reads before GET");
        let response = request(
            router(journal.0.clone()),
            "GET",
            "/app/thinking/api/validate-keys",
        )
        .await;
        assert_eq!(response.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&response.3).expect("validation is JSON");
        assert_eq!(
            body.as_object()
                .expect("contract object")
                .keys()
                .collect::<Vec<_>>(),
            ["key_validation"]
        );
        let validation = body["key_validation"]
            .as_object()
            .expect("validation object");
        assert_eq!(validation.len(), env.as_object().expect("env object").len());
        for result in validation.values() {
            assert!(result.get("reason_code").is_some());
        }
        assert_eq!(
            fs::read(journal.0.join("config/journal.json")).expect("config reads after GET"),
            before
        );
    }
    let one = Map::from_iter([(String::from("env"), json!({"OPENAI_API_KEY":"one"}))]);
    assert_eq!(
        solstone_core_thinking::providers::validate_keys_with(&one, &FailureValidator)["key_validation"]
            ["openai"]["reason_code"],
        "provider_rejected"
    );
}

#[tokio::test]
async fn confidential_operations_are_router_scoped_and_report_a_live_busy_operation() {
    let first_journal = journal_for_phase("none");
    write_committed_link(&first_journal.0);
    let second_journal = journal_for_phase("confidential_inactive");
    let (started_sender, started_receiver) = channel();
    let (release_sender, release_receiver) = channel();
    let first = router_with_runtime(
        first_journal.0.clone(),
        "https://portal.example/",
        Arc::new(ParkedPoll {
            started: started_sender,
            release: Mutex::new(release_receiver),
        }),
    );
    let second = router_with_runtime(
        second_journal.0.clone(),
        "https://portal.example/",
        Arc::new(PanicPoll),
    );

    let enable = request(
        first.clone(),
        "POST",
        "/app/thinking/api/confidential/enable",
    )
    .await;
    assert_eq!(enable.0, StatusCode::ACCEPTED);
    let enable_body: Value = serde_json::from_slice(&enable.3).expect("enable JSON");
    assert_eq!(enable_body["operation"]["phase"], "starting");
    assert!(enable_body["operation"]["elapsed_ms"].as_u64().is_some());
    let url = enable_body["operation"]["portal_url"]
        .as_str()
        .expect("consent URL");
    assert!(url.starts_with("https://portal.example/enable/spp?nonce="));
    let (instance, nonce) = consent_identity_and_nonce(&enable);
    assert_eq!(instance.len(), 36);
    assert_eq!(instance.matches('-').count(), 4);
    assert_eq!(nonce.len(), 52);
    assert!(
        nonce
            .bytes()
            .all(|byte| b"23456789ABCDEFGHJKMNPQRSTUVWXYZ".contains(&byte))
    );
    // ⛔ This was a `yield_now()` loop, and a yield is NOT a synchronization
    // primitive: the operation runs on a runtime worker, so yielding the test's
    // own task guarantees nothing about the worker's progress. Measured flaky at
    // 1 pass / 5 fail. Wait on the channel with a real deadline instead.
    // ⛔ And NOT `recv_timeout` either: that is a BLOCKING std call, and blocking
    // inside an async test holds the runtime worker so the operation can never be
    // scheduled -- measured 0 pass / 6 fail, strictly worse than the yield loop,
    // which at least yielded. Await between attempts instead.
    let began_by = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        match started_receiver.try_recv() {
            Ok(()) => break,
            Err(TryRecvError::Disconnected) => panic!("poll sender disconnected"),
            Err(TryRecvError::Empty) => {
                assert!(std::time::Instant::now() < began_by, "poll began");
                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            }
        }
    }

    // ⚠ And observing that poll STARTED does not mean the operation's phase has
    // settled -- the fake signals at the top of `poll()`, so the transition to
    // "waiting" can land after. Poll for the state rather than assuming it.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let providers_body: Value = loop {
        let providers = request(first.clone(), "GET", "/app/thinking/api/providers").await;
        let body: Value = serde_json::from_slice(&providers.3).expect("providers JSON");
        if body["active_lane"]["confidential_operation"]["phase"] == "waiting" {
            break body;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "confidential operation never reached \"waiting\"; last phase: {}",
            body["active_lane"]["confidential_operation"]["phase"]
        );
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    };
    assert_eq!(
        providers_body["active_lane"]["confidential_operation"]["phase"],
        "waiting"
    );
    let updated = request_with_body(
        first.clone(),
        "PUT",
        "/app/thinking/api/providers",
        Some(&json!({"lane":"byo","provider":"openai","model":"gpt-5"})),
    )
    .await;
    assert_eq!(updated.0, StatusCode::OK);
    let updated_body: Value = serde_json::from_slice(&updated.3).expect("updated providers JSON");
    // ⛔ Comparing the two snapshots WHOLE was unsatisfiable: the operation is
    // live and `elapsed_ms` advances between the reads, so equality could only
    // hold if both landed in the same millisecond. Measured failing on 26 vs 28.
    // ✅ The claim is that the PUT does not DISTURB the operation, and an
    // advancing clock is the operation working, not a disturbance -- so compare
    // the stable identity and assert the clock only moves forward.
    let strip_clock = |value: &Value| {
        let mut operation = value["active_lane"]["confidential_operation"].clone();
        operation
            .as_object_mut()
            .expect("operation object")
            .remove("elapsed_ms");
        operation
    };
    assert_eq!(strip_clock(&updated_body), strip_clock(&providers_body));
    let elapsed_of = |value: &Value| {
        value["active_lane"]["confidential_operation"]["elapsed_ms"]
            .as_u64()
            .expect("elapsed_ms")
    };
    assert!(
        elapsed_of(&providers_body) >= enable_body["operation"]["elapsed_ms"].as_u64().unwrap()
    );
    assert!(
        elapsed_of(&updated_body) >= elapsed_of(&providers_body),
        "elapsed_ms must not go backwards across the PUT"
    );
    let busy = request(
        first.clone(),
        "POST",
        "/app/thinking/api/confidential/enable",
    )
    .await;
    assert_eq!(busy.0, StatusCode::SERVICE_UNAVAILABLE);
    let busy_body: Value = serde_json::from_slice(&busy.3).expect("busy JSON");
    assert_top_level_keys(&busy_body, vec!["detail", "error", "reason_code"]);
    assert!(
        busy_body["error"]
            .as_str()
            .is_some_and(|error| !error.is_empty()),
        "a busy refusal carries owner words in error"
    );
    assert_eq!(busy_body["reason_code"], "service_busy");
    assert_eq!(busy_body["detail"], "operation already running");

    let second_providers = request(second, "GET", "/app/thinking/api/providers").await;
    let second_body: Value =
        serde_json::from_slice(&second_providers.3).expect("second providers JSON");
    assert_eq!(
        second_body["active_lane"]["confidential_operation"],
        Value::Null
    );
    let cases = corpus();
    let case = &cases["phases"]["confidential_inactive"][5];
    replay_full_recorded_case(
        "confidential_inactive",
        5,
        &second_journal.0,
        case,
        &second_providers,
    );
    release_sender.send(()).expect("release poll");
}

#[tokio::test]
async fn confidential_enable_bootstraps_or_repairs_identity_like_the_other_services() {
    // 0. A journal with no identity yet gets one, as the other services' turn-ons do
    let fresh = journal_for_phase("none");
    let fresh_app = router_with_runtime(
        fresh.0.clone(),
        "https://portal.example",
        Arc::new(EarlyAccessPoll),
    );
    let fresh_response = request(fresh_app, "POST", "/app/thinking/api/confidential/enable").await;
    assert_eq!(fresh_response.0, StatusCode::ACCEPTED);
    assert!(solstone_core_sol_link::committed::load_committed_identity(&fresh.0).is_ok());

    let journal = journal_for_phase("none");
    write_link_ca(&journal.0);
    let app = router_with_runtime(
        journal.0.clone(),
        "https://portal.example",
        Arc::new(EarlyAccessPoll),
    );

    // 1. CA without state is repaired from the existing CA, which is kept as it was
    let ca_before = fs::read(journal.0.join("link/ca/cert.pem")).unwrap();
    let ca_only = request(app.clone(), "POST", "/app/thinking/api/confidential/enable").await;
    assert_eq!(ca_only.0, StatusCode::ACCEPTED);
    assert_eq!(
        fs::read(journal.0.join("link/ca/cert.pem")).unwrap(),
        ca_before
    );
    assert!(solstone_core_sol_link::committed::load_committed_identity(&journal.0).is_ok());
    let _ = request(
        app.clone(),
        "POST",
        "/app/thinking/api/confidential/disable",
    )
    .await;

    // 2. CA plus matching state succeeds, link files are unchanged, and the URL verifies as service spp with exp - iat = 1800
    let instance_id = write_committed_link(&journal.0);
    let before = link_snapshot(&journal.0);
    let success = request(app.clone(), "POST", "/app/thinking/api/confidential/enable").await;
    assert_eq!(success.0, StatusCode::ACCEPTED);
    assert_eq!(link_snapshot(&journal.0), before);
    let success_body: Value = serde_json::from_slice(&success.3).expect("enable JSON");
    let portal_url = success_body["operation"]["portal_url"]
        .as_str()
        .expect("portal_url");
    let (path, query) = portal_url
        .strip_prefix("https://portal.example")
        .expect("prefix")
        .split_once('?')
        .expect("query params");
    assert_eq!(path, "/enable/spp");
    let params: std::collections::BTreeMap<_, _> = query
        .split('&')
        .map(|p| p.split_once('=').expect("pair"))
        .collect();
    assert_eq!(params.len(), 4);
    assert_eq!(params["instance"], instance_id);
    let nonce = params["nonce"];
    assert_eq!(nonce.len(), 52);
    let compact = solstone_core_sol_link::home_reach::percent_decode(params["assertion"]).unwrap();
    let _ca_pubkey =
        solstone_core_sol_link::home_reach::percent_decode(params["ca_pubkey"]).unwrap();
    #[cfg(feature = "full-tests")]
    assert!(
        solstone_core_sol_link::home_reach::verify_service_enable_compact(&_ca_pubkey, &compact)
    );
    let claims =
        solstone_core_sol_link::home_reach::decode_service_enable_claims(&compact).unwrap();
    assert_eq!(claims["iss"], format!("home:{instance_id}"));
    assert_eq!(claims["aud"], "solstone-reach");
    assert_eq!(claims["scope"], "services.enable");
    assert_eq!(claims["instance_id"], instance_id);
    assert_eq!(claims["nonce"], nonce);
    assert_eq!(claims["service"], "spp");
    let iat = claims["iat"].as_i64().expect("iat integer");
    let exp = claims["exp"].as_i64().expect("exp integer");
    assert_eq!(exp - iat, 1800);

    // 3. Drifted state.json is repaired from the existing CA, which is kept as it was
    let drifted_journal = journal_for_phase("none");
    write_link_ca(&drifted_journal.0);
    let drifted = "11111111-1111-8111-8111-111111111111";
    write_link_state(&drifted_journal.0, drifted);
    let ca_before = fs::read(drifted_journal.0.join("link/ca/cert.pem")).unwrap();
    let drifted_app = router_with_runtime(
        drifted_journal.0.clone(),
        "https://portal.example",
        Arc::new(EarlyAccessPoll),
    );
    let drifted_response = request(
        drifted_app.clone(),
        "POST",
        "/app/thinking/api/confidential/enable",
    )
    .await;
    assert_eq!(drifted_response.0, StatusCode::ACCEPTED);
    assert_eq!(
        fs::read(drifted_journal.0.join("link/ca/cert.pem")).unwrap(),
        ca_before
    );
    let repaired = solstone_core_sol_link::committed::load_committed_identity(&drifted_journal.0)
        .expect("state repaired from the existing CA");
    assert_ne!(repaired.instance_id(), drifted);

    // 4. An established identity whose CA is missing is never silently replaced: it refuses
    let fallback_journal = journal_for_phase("none");
    let stored = "22222222-2222-8222-8222-222222222222";
    write_link_state(&fallback_journal.0, stored);
    let fallback = router_with_runtime(
        fallback_journal.0.clone(),
        "https://portal.example",
        Arc::new(EarlyAccessPoll),
    );
    let before = link_snapshot(&fallback_journal.0);
    let response = request(
        fallback.clone(),
        "POST",
        "/app/thinking/api/confidential/enable",
    )
    .await;
    assert_eq!(response.0, StatusCode::INTERNAL_SERVER_ERROR);
    let body: Value = serde_json::from_slice(&response.3).expect("refusal JSON");
    assert_eq!(body["reason_code"], "settings_operation_failed");
    assert_eq!(link_snapshot(&fallback_journal.0), before);
    let providers = request(fallback, "GET", "/app/thinking/api/providers").await;
    let providers_body: Value = serde_json::from_slice(&providers.3).expect("providers JSON");
    let operation = &providers_body["active_lane"]["confidential_operation"];
    assert_eq!(operation["phase"], "repair_needed");
    assert!(operation["portal_url"].is_null());
    assert_eq!(operation["retryable"], true);
}

#[tokio::test]
async fn confidential_enable_refuses_corrupt_identity_and_settles_preparation_without_consent() {
    async fn assert_refusal(journal: &Path) {
        let (started_tx, started_rx) = channel();
        let (_release_tx, release_rx) = channel();
        let app = router_with_runtime(
            journal.to_path_buf(),
            "https://portal.example",
            Arc::new(ParkedPoll {
                started: started_tx,
                release: Mutex::new(release_rx),
            }),
        );
        let before = link_snapshot(journal);
        let response = request(app.clone(), "POST", "/app/thinking/api/confidential/enable").await;
        assert_eq!(response.0, StatusCode::INTERNAL_SERVER_ERROR);
        let body: Value = serde_json::from_slice(&response.3).expect("refusal JSON");
        assert_top_level_keys(&body, vec!["detail", "error", "reason_code"]);
        assert!(
            body["error"]
                .as_str()
                .is_some_and(|error| !error.is_empty()),
            "the refusal carries owner words in error"
        );
        assert_eq!(body["reason_code"], "settings_operation_failed");
        assert_eq!(
            body["detail"],
            solstone_core_convey_http::window_catalog::text(
                solstone_core_convey_http::window_catalog::ENGLISH,
                "journal.window.thinking.error.status.generic",
            )
        );
        assert_eq!(link_snapshot(journal), before);
        let providers = request(app, "GET", "/app/thinking/api/providers").await;
        let providers_body: Value = serde_json::from_slice(&providers.3).expect("providers JSON");
        let operation = &providers_body["active_lane"]["confidential_operation"];
        assert_eq!(operation["phase"], "repair_needed");
        assert!(operation["portal_url"].is_null());
        assert_eq!(operation["retryable"], true);
        assert!(started_rx.try_recv().is_err(), "poll must not be called");
    }

    // Corrupt CA
    let corrupt = journal_for_phase("none");
    write_committed_link(&corrupt.0);
    fs::write(corrupt.0.join("link/ca/cert.pem"), b"not a cert").unwrap();
    assert_refusal(&corrupt.0).await;

    #[cfg(feature = "full-tests")]
    {
        use solstone_core_sol_link::home_reach::{HomeReachFaultGuard, HomeReachFaultPrimitive};
        for primitive in [
            HomeReachFaultPrimitive::HeaderJsonSerialization,
            HomeReachFaultPrimitive::ClaimsJsonSerialization,
            HomeReachFaultPrimitive::SigningKeyLoad,
            HomeReachFaultPrimitive::EcdsaSign,
        ] {
            let fault_journal = journal_for_phase("none");
            write_committed_link(&fault_journal.0);
            let guard = HomeReachFaultGuard::install(primitive);
            assert_refusal(&fault_journal.0).await;
            assert!(guard.was_consumed());
        }
    }
}

#[tokio::test]
async fn clearing_a_key_only_forgets_that_providers_confidential_restore_choice() {
    let prior = json!({"provider": "google", "model": "gemini-pro-latest"});
    let endpoint = json!({"endpoint_url": "https://prior.example", "served_model_id": "prior"});
    let active = json!({"provider": "local", "model": "local/qwen3.5-4b"});
    for (case, clear, has_key, has_prior, has_model) in [
        ("clear", "GOOGLE_API_KEY", true, true, true),
        ("prior-only", "GOOGLE_API_KEY", false, true, false),
        ("model-only", "GOOGLE_API_KEY", false, false, true),
        ("other", "OPENAI_API_KEY", true, true, true),
    ] {
        let journal = TempDir::new(case);
        let mut service = confidential();
        service["prior_active"] = if has_prior {
            prior.clone()
        } else {
            Value::Null
        };
        service["prior_local_endpoint"] = endpoint.clone();
        let mut config = established(json!({
            "env": {"OPENAI_API_KEY": "other-key"},
            "providers": {
                "active": active,
                "local": {
                    "endpoint_url": service["endpoint_url"],
                    "served_model_id": service["served_model_id"],
                    "credential": "corpus-confidential-credential"
                },
                "byo_models": {"openai": "gpt-5"}
            },
            "services": {"confidential": service}
        }));
        if has_key {
            config["env"]["GOOGLE_API_KEY"] = json!("test-key");
        }
        if has_model {
            config["providers"]["byo_models"]["google"] = prior["model"].clone();
        }
        journal.config(config);
        let app = router(journal.0.clone());
        let cleared = request_with_body(
            app.clone(),
            "PUT",
            "/app/thinking/api/keys",
            Some(&json!({"env_var": clear, "value": ""})),
        )
        .await;
        assert_eq!(cleared.0, StatusCode::OK, "{case}");
        let saved = solstone_core_thinking::read_config(&journal.0).unwrap();
        assert!(saved["env"].get(clear).is_none());
        assert_eq!(saved["providers"]["active"], active);
        let keeps_google = clear == "OPENAI_API_KEY";
        let expected = keeps_google.then_some(&prior);
        assert_eq!(
            saved["services"]["confidential"]
                .get("prior_active")
                .filter(|p| !p.is_null()),
            expected,
            "{case}"
        );
        assert_eq!(
            saved["providers"]["byo_models"].get("google"),
            expected.map(|p| &p["model"])
        );
        let preview = request(app.clone(), "GET", "/app/thinking/api/providers").await;
        assert_eq!(preview.0, StatusCode::OK);
        let body: Value = serde_json::from_slice(&preview.3).unwrap();
        assert_eq!(
            body["confidential_fallback"]["prior_provider"],
            json!(expected.map(|p| &p["provider"]))
        );
        assert_eq!(body["configuration_guidance"].is_object(), keeps_google);

        let disabled = request(
            app.clone(),
            "POST",
            "/app/thinking/api/confidential/disable",
        )
        .await;
        assert_eq!(disabled.0, StatusCode::OK);
        let restored = solstone_core_thinking::read_config(&journal.0).unwrap();
        assert_eq!(restored["providers"].get("active"), expected, "{case}");
        assert_eq!(restored["providers"]["local"], endpoint);
        if !keeps_google {
            assert_eq!(
                solstone_core_thinking::providers::ui_lane(&restored),
                "none"
            );
        }
    }
}

#[tokio::test]
async fn confidential_handoff_provisions_and_disable_restores_the_prior_provider() {
    let journal = TempDir::new("confidential-provision");
    let prior_local = json!({
        "endpoint_url": "https://prior.example/v1",
        "served_model_id": "prior-model",
        "credential": "prior-credential",
        "unrelated": "preserved",
    });
    let prior_active = json!({"provider": "openai", "model": "gpt-5"});
    journal.config(established(json!({
        "providers": {"local": prior_local.clone(), "active": prior_active.clone()},
        "services": {"other": {"kept": true}},
    })));
    write_committed_link(&journal.0);
    let handoff = json!({
        "endpoint_url": "https://handoff.example/v1",
        "served_model_id": "handoff-model",
        "credential": "handoff-credential",
        "account_id": "account",
        "created_at": "2026-01-01T00:00:00+00:00",
    })
    .as_object()
    .expect("handoff object")
    .clone();
    let app = router_with_runtime(
        journal.0.clone(),
        "https://portal.example",
        Arc::new(SuccessPoll { payload: handoff }),
    );

    let enable = request(app.clone(), "POST", "/app/thinking/api/confidential/enable").await;
    assert_eq!(enable.0, StatusCode::ACCEPTED);
    wait_for_operation_phase(app.clone(), "not_verified").await;
    let provisioned = solstone_core_thinking::read_config(&journal.0).expect("config reads");
    assert_eq!(
        provisioned["providers"]["active"],
        json!({"provider": "local", "model": "local/qwen3.5-4b"})
    );
    assert_eq!(
        provisioned["providers"]["local"],
        json!({
            "endpoint_url": "https://handoff.example",
            "served_model_id": "handoff-model",
            "credential": "handoff-credential",
            "unrelated": "preserved",
        })
    );
    assert_eq!(
        provisioned["services"]["confidential"]["prior_active"],
        prior_active
    );
    assert_eq!(
        provisioned["services"]["confidential"]["prior_local_endpoint"],
        prior_local
    );

    let disable = request(app, "POST", "/app/thinking/api/confidential/disable").await;
    assert_eq!(disable.0, StatusCode::OK);
    let disable_body: Value = serde_json::from_slice(&disable.3).expect("disable JSON");
    assert_eq!(
        disable_body["result"],
        json!({"was_enabled": true, "credential_preserved": false})
    );
    let restored = solstone_core_thinking::read_config(&journal.0).expect("config rereads");
    assert_eq!(restored["providers"]["active"], prior_active);
    assert_eq!(restored["providers"]["local"], prior_local);
    assert_eq!(restored["services"], json!({"other": {"kept": true}}));
}

#[tokio::test]
async fn confidential_worker_panic_is_supervised_and_allows_a_later_enable() {
    let journal = journal_for_phase("none");
    write_committed_link(&journal.0);
    let app = router_with_runtime(
        journal.0.clone(),
        "https://portal.example",
        Arc::new(PanicPoll),
    );
    let first = request(app.clone(), "POST", "/app/thinking/api/confidential/enable").await;
    assert_eq!(first.0, StatusCode::ACCEPTED);
    let body = wait_for_operation_phase(app.clone(), "repair_needed").await;
    assert_eq!(
        body["active_lane"]["confidential_operation"]["retryable"],
        true
    );
    let second = request(app, "POST", "/app/thinking/api/confidential/enable").await;
    assert_eq!(second.0, StatusCode::ACCEPTED);
}

#[tokio::test]
async fn confidential_disable_and_recheck_refusals_preserve_the_exact_envelope() {
    let journal = journal_for_phase("none");
    let before = fs::read(journal.0.join("config/journal.json")).expect("config reads");
    let disable = request(
        router(journal.0.clone()),
        "POST",
        "/app/thinking/api/confidential/disable",
    )
    .await;
    assert_eq!(disable.0, StatusCode::OK);
    let disable_body: Value = serde_json::from_slice(&disable.3).expect("disable JSON");
    assert_eq!(
        disable_body,
        json!({
            "success": true,
            "service": "spp",
            "result": {"was_enabled": false, "credential_preserved": false},
        })
    );
    assert_eq!(
        fs::read(journal.0.join("config/journal.json")).expect("config rereads"),
        before
    );

    let recheck = request(
        router(journal.0.clone()),
        "POST",
        "/app/thinking/api/confidential/recheck",
    )
    .await;
    assert_eq!(recheck.0, StatusCode::BAD_REQUEST);
    let recheck_body: Value = serde_json::from_slice(&recheck.3).expect("recheck JSON");
    assert_top_level_keys(&recheck_body, vec!["detail", "error", "reason_code"]);
    assert_eq!(recheck_body["reason_code"], "invalid_operation_for_state");
    assert_eq!(
        recheck_body["detail"],
        "confidential processing is not active."
    );

    let configured = journal_for_phase("confidential_inactive");
    let enable = request(
        router(configured.0.clone()),
        "POST",
        "/app/thinking/api/confidential/enable",
    )
    .await;
    assert_eq!(enable.0, StatusCode::BAD_REQUEST);
    let enable_body: Value = serde_json::from_slice(&enable.3).expect("enable JSON");
    assert_top_level_keys(&enable_body, vec!["detail", "error", "reason_code"]);
    assert_eq!(enable_body["reason_code"], "invalid_operation_for_state");
    assert_eq!(
        enable_body["detail"],
        "confidential processing is already set up."
    );
}

#[tokio::test]
async fn confidential_disable_config_lock_refusal_has_the_exact_envelope() {
    let journal = journal_for_phase("none");
    fs::create_dir(journal.0.join("config/journal.json.lock")).expect("lock obstruction creates");
    let response = request(
        router(journal.0.clone()),
        "POST",
        "/app/thinking/api/confidential/disable",
    )
    .await;
    assert_eq!(response.0, StatusCode::SERVICE_UNAVAILABLE);
    let body: Value = serde_json::from_slice(&response.3).expect("refusal JSON");
    assert_top_level_keys(&body, vec!["detail", "error", "reason_code"]);
    assert_eq!(body["reason_code"], "config_busy");
    assert_eq!(
        body["error"],
        "those settings couldn't be saved right now because they were busy. try again in a moment."
    );
    assert_eq!(body["detail"], "your settings are busy. try again.");
}

#[tokio::test]
async fn provider_runtime_projection_derives_retry_state_in_both_directions() {
    let journal = journal_for_phase("none");
    write_runtime_health(&journal.0, 7, "failed", Value::Null);
    let app = router(journal.0.clone());
    let first = request(app.clone(), "GET", "/app/thinking/api/providers").await;
    let first_body: Value = serde_json::from_slice(&first.3).expect("providers JSON");
    let first_runtime = &first_body["local_runtime"];
    assert_eq!(first_runtime["health_revision"], 7);
    assert_eq!(first_runtime["retry_revision"], 0);
    assert_eq!(first_runtime["retry_pending"], false);
    assert_eq!(first_runtime["can_retry"], true);
    assert_eq!(first_runtime["poll"], false);

    write_runtime_health(
        &journal.0,
        8,
        "retry-requested",
        json!("retry-token-requested"),
    );
    write_runtime_retry(&journal.0, 4);
    let second = request(app, "GET", "/app/thinking/api/providers").await;
    let second_body: Value = serde_json::from_slice(&second.3).expect("providers JSON");
    let second_runtime = &second_body["local_runtime"];
    assert_eq!(second_runtime["phase"], "retry-requested");
    assert_eq!(second_runtime["reason_code"], "retry-token-requested");
    assert_eq!(second_runtime["health_revision"], 8);
    assert_eq!(second_runtime["retry_revision"], 4);
    assert_eq!(second_runtime["retry_pending"], true);
    assert_eq!(second_runtime["can_retry"], false);
    assert_eq!(second_runtime["poll"], true);
}

#[tokio::test]
async fn confidential_routes_are_session_gated_and_registered_404s_stay_unchanged() {
    let sibling = "/app/thinking/api/brain/check";
    for path in [
        "/app/thinking/api/confidential/enable",
        "/app/thinking/api/confidential/disable",
        "/app/thinking/api/confidential/recheck",
    ] {
        let unestablished = TempDir::new("confidential-unestablished");
        let response = request(router(unestablished.0.clone()), "POST", path).await;
        let sibling_response = request(router(unestablished.0.clone()), "POST", sibling).await;
        assert_eq!(response.0, StatusCode::FOUND, "{path} unestablished");
        assert_eq!(
            response.0, sibling_response.0,
            "{path} unestablished sibling"
        );
        assert_eq!(response.2.as_deref(), Some("/init"));
        let corrupt = TempDir::new("confidential-corrupt");
        corrupt.corrupt_config();
        let response = request(router(corrupt.0.clone()), "POST", path).await;
        let sibling_response = request(router(corrupt.0.clone()), "POST", sibling).await;
        assert_eq!(
            response.0,
            StatusCode::INTERNAL_SERVER_ERROR,
            "{path} corrupt"
        );
        assert_eq!(response.0, sibling_response.0, "{path} corrupt sibling");
        let body: Value = serde_json::from_slice(&response.3).expect("corrupt envelope JSON");
        assert_top_level_keys(&body, vec!["detail", "error", "reason_code"]);
        assert_eq!(body["reason_code"], "corrupt_config");
    }
    for phase in [
        "none",
        "bundled_local",
        "byo_cloud",
        "byo_endpoint",
        "confidential_inactive",
        "confidential",
    ] {
        let journal = journal_for_phase(phase);
        for path in [
            "/app/thinking/background",
            "/app/thinking/static/nope.js",
            "/app/thinking/static/../../../etc/passwd",
        ] {
            let response = request(router(journal.0.clone()), "GET", path).await;
            assert_eq!(response.0, StatusCode::NOT_FOUND, "{phase} {path}");
        }
    }
}

#[tokio::test]
async fn confidential_disable_while_worker_is_parked_cancels_operation_and_prevents_provisioning() {
    let journal = journal_for_phase("none");
    write_committed_link(&journal.0);
    let (started_sender, started_receiver) = channel();
    let (release_sender, release_receiver) = channel();
    let handoff = json!({
        "endpoint_url": "https://handoff.example/v1",
        "served_model_id": "handoff-model",
        "credential": "handoff-credential",
        "account_id": "account",
        "created_at": "2026-01-01T00:00:00+00:00",
    })
    .as_object()
    .expect("handoff object")
    .clone();

    let app = router_with_runtime(
        journal.0.clone(),
        "https://portal.example/",
        Arc::new(ParkedSuccessPoll {
            started: started_sender,
            release: Mutex::new(release_receiver),
            payload: handoff,
        }),
    );

    let enable = request(app.clone(), "POST", "/app/thinking/api/confidential/enable").await;
    assert_eq!(enable.0, StatusCode::ACCEPTED);

    let began_by = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        match started_receiver.try_recv() {
            Ok(()) => break,
            Err(TryRecvError::Disconnected) => panic!("poll sender disconnected"),
            Err(TryRecvError::Empty) => {
                assert!(std::time::Instant::now() < began_by, "poll began");
                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            }
        }
    }

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        let providers = request(app.clone(), "GET", "/app/thinking/api/providers").await;
        let body: Value = serde_json::from_slice(&providers.3).expect("providers JSON");
        if body["active_lane"]["confidential_operation"]["phase"] == "waiting" {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "operation reaches waiting"
        );
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }

    let disable = request(
        app.clone(),
        "POST",
        "/app/thinking/api/confidential/disable",
    )
    .await;
    assert_eq!(disable.0, StatusCode::OK);

    release_sender.send(()).expect("release poll");

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        let providers = request(app.clone(), "GET", "/app/thinking/api/providers").await;
        let body: Value = serde_json::from_slice(&providers.3).expect("providers JSON");
        if body["active_lane"]["confidential_operation"]["phase"] == "revoked" {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "operation reaches revoked"
        );
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }

    let cfg = solstone_core_thinking::read_config(&journal.0).expect("config reads");
    assert!(
        cfg.get("services")
            .and_then(Value::as_object)
            .and_then(|s| s.get("confidential"))
            .is_none(),
        "confidential block must not be provisioned after cancel"
    );
}

struct ContinuePoll;

impl ConfidentialPoll for ContinuePoll {
    fn poll(&self, _base_url: &str, _nonce: &str) -> PollOutcome {
        PollOutcome::Continue
    }
}

#[tokio::test]
async fn confidential_turn_on_right_after_turn_off_is_accepted() {
    let journal = journal_for_phase("none");
    write_committed_link(&journal.0);
    let app = router_with_runtime(
        journal.0.clone(),
        "https://portal.example/",
        Arc::new(ContinuePoll),
    );

    let enable = request(app.clone(), "POST", "/app/thinking/api/confidential/enable").await;
    assert_eq!(enable.0, StatusCode::ACCEPTED);
    let disable = request(
        app.clone(),
        "POST",
        "/app/thinking/api/confidential/disable",
    )
    .await;
    assert_eq!(disable.0, StatusCode::OK);

    let again = request(app.clone(), "POST", "/app/thinking/api/confidential/enable").await;
    assert_eq!(
        again.0,
        StatusCode::ACCEPTED,
        "a turned-off turn-on does not hold the next one"
    );
}

#[tokio::test]
async fn confidential_enable_cancelled_during_pre_attempt_hook_skips_attempt_write_and_spawn() {
    let journal = journal_for_phase("none");
    write_committed_link(&journal.0);
    let (in_hook_tx, in_hook_rx) = channel();
    let (done_tx, done_rx) = channel();
    let done_rx = Mutex::new(done_rx);

    let before_attempt = Arc::new(move || {
        in_hook_tx.send(()).expect("hook entered");
        done_rx
            .lock()
            .expect("done_rx lock")
            .recv()
            .expect("hook released");
    });

    let app = router_with_runtime_override(
        journal.0.clone(),
        ConfidentialRuntimeOverride {
            portal_base_url: "https://portal.example/".to_owned(),
            poll: Arc::new(PanicPoll),
            before_attempt: Some(before_attempt),
            now: Arc::new(Instant::now),
            sleep: Arc::new(|_| ()),
            access: None,
        },
    );

    let app_for_enable = app.clone();
    let enable_handle = tokio::spawn(async move {
        request(
            app_for_enable,
            "POST",
            "/app/thinking/api/confidential/enable",
        )
        .await
    });

    let began_by = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        match in_hook_rx.try_recv() {
            Ok(()) => break,
            Err(TryRecvError::Disconnected) => panic!("hook sender disconnected"),
            Err(TryRecvError::Empty) => {
                assert!(std::time::Instant::now() < began_by, "hook began");
                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
            }
        }
    }

    let disable = request(
        app.clone(),
        "POST",
        "/app/thinking/api/confidential/disable",
    )
    .await;
    assert_eq!(disable.0, StatusCode::OK);

    done_tx.send(()).expect("release hook");

    let enable = enable_handle.await.expect("enable task finishes");
    assert_eq!(enable.0, StatusCode::ACCEPTED);
    let enable_body: Value = serde_json::from_slice(&enable.3).expect("enable JSON");
    assert_eq!(enable_body["operation"]["phase"], "revoked");

    let cfg = solstone_core_thinking::read_config(&journal.0).expect("config reads");
    let services = cfg.get("services").and_then(Value::as_object);
    assert!(
        services
            .and_then(|s| s.get("confidential_attempt"))
            .is_none(),
        "no turn-on attempt is recorded when cancelled before it is written"
    );
    assert!(
        services.and_then(|s| s.get("confidential")).is_none(),
        "confidential block must not exist"
    );
}

// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use jiff::Timestamp;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_format::content::body_records::{
    BODY_RECORDS_FILE, BodyRow, RowKind, encode_rows,
};
use solstone_core_generate::{
    ClientError, ContentPart, GenerateRequest, GenerateResponse, GeneratedResponse, RefusalReason,
    RefusedResponse,
};
use solstone_core_generate_wire::PRIVATE_GLOW_WORDS_CONTEXT;
use solstone_core_location::glow::clean_location_label;

use super::context::{
    EntityCatalog, MAX_CONTEXT_BYTES, OwnerContext, gather_day_context,
    gather_fallback_location_places, load_entity_catalog,
};
use super::decay::{
    HistoryEvent, ImportanceTier, LedgerEntry, MAX_WORDS, ModelDelta, ModelRefineItem,
    ModelWordItem, TypedWordsProjection, WireWordKind, WordKind, WordsLedger, apply_post_hook,
    half_life_days, normalize_word, project_current_words, project_typed_words,
};
use super::store::{
    FAILURE_BACKOFF_MS, OUTCOME_INVALID_OUTPUT, OUTCOME_OK, OUTCOME_QUIET, OUTCOME_REFUSED,
    WordsState, clear_in_flight_locked, current_path, ledger_path, publish_day_locked,
    record_corrupt_ledger_deferred_locked, record_failure_backoff_locked,
    record_quiet_empty_locked, state_path, typed_path, words_dir,
};
use super::{
    PostDiscoveryAction, RefreshOutcome, plan_post_discovery_action,
    refresh_after_daily_with_executor, refresh_for_day_with_executor, run_quiet_tick,
};

struct TestLogCapture {
    messages: Mutex<Vec<String>>,
}

impl log::Log for TestLogCapture {
    fn enabled(&self, _metadata: &log::Metadata<'_>) -> bool {
        true
    }

    fn log(&self, record: &log::Record<'_>) {
        if let Ok(mut guard) = self.messages.lock() {
            guard.push(format!("{}", record.args()));
        }
    }

    fn flush(&self) {}
}

fn log_capture() -> &'static TestLogCapture {
    static CAPTURE: OnceLock<TestLogCapture> = OnceLock::new();
    let capture = CAPTURE.get_or_init(|| TestLogCapture {
        messages: Mutex::new(Vec::new()),
    });
    let _ = log::set_logger(capture);
    log::set_max_level(log::LevelFilter::Trace);
    capture
}

fn generated_ok(text: impl Into<String>) -> Result<GenerateResponse, ClientError> {
    Ok(GenerateResponse::Generated(Box::new(GeneratedResponse {
        id: None,
        text: text.into(),
        model: "test-model".to_owned(),
        usage: json!({"input_tokens": 100, "output_tokens": 30}),
        finish_reason: "stop".to_owned(),
        thinking: None,
        schema_validation: None,
        input_budget: None,
        request_budget: None,
        inference: None,
        hints_applied: Vec::new(),
    })))
}

fn refused_response(detail: &str) -> Result<GenerateResponse, ClientError> {
    Ok(GenerateResponse::Refused(RefusedResponse {
        id: None,
        reason: RefusalReason::ProviderResponseInvalid,
        reason_code: None,
        retryable: true,
        blocking: false,
        reset_at_ms: None,
        provider: Some("test".to_owned()),
        detail: detail.to_owned(),
    }))
}

fn request_text(req: &GenerateRequest) -> String {
    req.contents
        .iter()
        .filter_map(|part| match part {
            ContentPart::Text { text } => Some(text.as_str()),
            ContentPart::Image { .. } => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn init_journal(owner_name: &str, extra_config: Value) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("config")).unwrap();
    let mut cfg = json!({
        "identity": {
            "name": owner_name,
            "timezone": "America/Denver"
        }
    });
    if let Some(extra) = extra_config.as_object() {
        let map = cfg.as_object_mut().unwrap();
        for (k, v) in extra {
            map.insert(k.clone(), v.clone());
        }
    }
    fs::write(root.join("config/journal.json"), cfg.to_string()).unwrap();
    write_facet(root, "personal", "Personal", false);
    dir
}

fn write_facet(root: &Path, slug: &str, title: &str, muted: bool) {
    let dir = root.join("facets").join(slug);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("facet.json"),
        json!({"title": title, "muted": muted}).to_string(),
    )
    .unwrap();
}

fn write_entity(root: &Path, slug: &str, value: Value, personal_desc: Option<&str>) {
    let dir = root.join("entities").join(slug);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("entity.json"), value.to_string()).unwrap();
    if let Some(desc) = personal_desc {
        let fdir = root.join("facets/personal/entities").join(slug);
        fs::create_dir_all(&fdir).unwrap();
        fs::write(
            fdir.join("entity.json"),
            json!({"description": desc}).to_string(),
        )
        .unwrap();
    }
}

fn write_experience(root: &Path, facet: &str, day: &str, record: Value) {
    let dir = root.join("facets").join(facet).join("experiences");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{day}.jsonl"));
    let mut existing = fs::read_to_string(&path).unwrap_or_default();
    existing.push_str(&record.to_string());
    existing.push('\n');
    fs::write(path, existing).unwrap();
}

fn write_activity(root: &Path, facet: &str, day: &str, record: Value) {
    let dir = root.join("facets").join(facet).join("activities");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{day}.jsonl"));
    let mut existing = fs::read_to_string(&path).unwrap_or_default();
    existing.push_str(&record.to_string());
    existing.push('\n');
    fs::write(path, existing).unwrap();
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[allow(clippy::too_many_arguments)]
fn write_glow_segment(
    root: &Path,
    day: &str,
    stream: &str,
    key: &str,
    id: &str,
    typed_text: &str,
    voice_text: Option<&str>,
    receipted: bool,
    owner_deleted_flag: bool,
) {
    let seg_dir = root.join("chronicle").join(day).join(stream).join(key);
    fs::create_dir_all(&seg_dir).unwrap();

    let mut media = Vec::new();
    if let Some(spoken) = voice_text {
        let wav_name = "glow-001.gwav";
        let gtext_name = "glow-001.gtext";
        media.push(json!({
            "file": wav_name,
            "kind": "voice",
            "at_ms": 1000,
            "samples": 16000
        }));
        let header = json!({
            "raw": wav_name,
            "_solstone_processing": {
                "state": "analyzed",
                "handler": "transcribe"
            }
        });
        let row = json!({
            "timing": {"start": 0.5, "end": 4.0},
            "text": spoken
        });
        fs::write(seg_dir.join(gtext_name), format!("{header}\n{row}\n")).unwrap();
    }

    let manifest = json!({
        "id": id,
        "source": "glow",
        "owner": true,
        "opened_at": format!("{}-{}-{}T07:30:00Z", &day[0..4], &day[4..6], &day[6..8]),
        "duration_ms": 30_000,
        "text": typed_text,
        "text_at_ms": 500,
        "typing_ms": [[500, 1500]],
        "media": media
    });
    let manifest_bytes = serde_json::to_vec(&manifest).unwrap();
    fs::write(seg_dir.join("glow.json"), &manifest_bytes).unwrap();

    let cid = "device-test-cid";
    let event = json!({
        "record_type": "device_ingest",
        "source": "glow",
        "cid": cid,
        "day": day,
        "stream": stream,
        "segment": key,
        "files": [
            {
                "written": "glow.json",
                "size": manifest_bytes.len() as u64,
                "sha256": sha256_hex(&manifest_bytes)
            }
        ]
    });
    fs::write(seg_dir.join("events.jsonl"), format!("{event}\n")).unwrap();

    if receipted {
        let recv_dir = root.join("config/glow/received");
        fs::create_dir_all(&recv_dir).unwrap();
        let receipt = json!({
            "done": true,
            "cid": cid,
            "day": day,
            "stream": stream,
            "key": key
        });
        fs::write(recv_dir.join(id), receipt.to_string()).unwrap();
    }

    if owner_deleted_flag {
        fs::write(
            seg_dir.join("tombstone.json"),
            json!({"reason": "owner_segment_delete", "manifest": ["glow.json"]}).to_string(),
        )
        .unwrap();
    }
}

fn setup_body_records_day(root: &Path, day: &str) {
    fs::create_dir_all(root.join("imports")).unwrap();
    fs::write(
        root.join("imports/.apple_health-zone.json"),
        r#"{"zone":"America/Denver"}"#,
    )
    .unwrap();
    write_facet(root, "body", "Body", false);

    let iso = format!("{}-{}-{}", &day[0..4], &day[4..6], &day[6..8]);
    let stream = "import.apple_health";

    let mut sleep = BodyRow::new(
        RowKind::Experience,
        "s1".to_owned(),
        "apple_health",
        "HKCategoryTypeIdentifierSleepAnalysis",
        "Deep sleep 7.8 hours (118 min deep)".to_owned(),
    );
    sleep.experience = Some("sleep".to_owned());
    sleep.start = Some(format!("{iso} 01:00:00 -0700"));
    sleep.end = Some(format!("{iso} 07:30:00 -0700"));
    sleep.by = Some("Watch".to_owned());

    let mut run = BodyRow::new(
        RowKind::Experience,
        "w1".to_owned(),
        "apple_health",
        "HKWorkoutActivityTypeRunning",
        "Morning trail run 42 min 148 bpm 5.4 km".to_owned(),
    );
    run.experience = Some("workout".to_owned());
    run.start = Some(format!("{iso} 08:00:00 -0700"));
    run.end = Some(format!("{iso} 08:42:00 -0700"));
    run.by = Some("Watch".to_owned());

    let mut yoga = BodyRow::new(
        RowKind::Experience,
        "w2".to_owned(),
        "apple_health",
        "HKWorkoutActivityTypeYoga",
        "Evening yoga 30 min 94 bpm".to_owned(),
    );
    yoga.experience = Some("workout".to_owned());
    yoga.start = Some(format!("{iso} 18:00:00 -0700"));
    yoga.end = Some(format!("{iso} 18:30:00 -0700"));
    yoga.by = Some("Watch".to_owned());

    for (win, row) in [
        ("010000_3600", &sleep),
        ("080000_3600", &run),
        ("180000_3600", &yoga),
    ] {
        let dir = root.join("chronicle").join(day).join(stream).join(win);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(BODY_RECORDS_FILE),
            encode_rows(std::slice::from_ref(row)),
        )
        .unwrap();
    }

    let acts_dir = root.join("facets/body/activities");
    fs::create_dir_all(&acts_dir).unwrap();
    let rows = [
        json!({
            "id": "body_sleep_1",
            "source": "body",
            "activity": "sleep",
            "account": {"key": format!("{stream}\u{1f}s1"), "start": sleep.start, "end": sleep.end}
        }),
        json!({
            "id": "body_run_1",
            "source": "body",
            "activity": "workout",
            "account": {"key": format!("{stream}\u{1f}w1"), "start": run.start, "end": run.end}
        }),
        json!({
            "id": "body_yoga_1",
            "source": "body",
            "activity": "workout",
            "account": {"key": format!("{stream}\u{1f}w2"), "start": yoga.start, "end": yoga.end}
        }),
    ];
    let body_jsonl = rows
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    fs::write(acts_dir.join(format!("{day}.jsonl")), body_jsonl).unwrap();
}

#[test]
fn s1_empty_journal_makes_zero_calls_and_leaves_words_dir_absent() {
    let dir = init_journal("Samantha Lee", json!({}));
    let calls = Arc::new(AtomicUsize::new(0));
    let calls_ref = Arc::clone(&calls);
    let now: Timestamp = "2026-12-02T15:00:00Z".parse().unwrap();

    let outcome = refresh_for_day_with_executor(
        dir.path(),
        "20261201",
        now,
        &move |_: &GenerateRequest| {
            calls_ref.fetch_add(1, Ordering::SeqCst);
            generated_ok("{}")
        },
        &|| Ok(()),
    )
    .unwrap();

    assert_eq!(outcome, RefreshOutcome::QuietNoData);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(!words_dir(dir.path()).exists());
    let state: WordsState =
        serde_json::from_slice(&fs::read(state_path(dir.path())).unwrap()).unwrap();
    assert_eq!(state.last_tended_day.as_deref(), Some("20261201"));
    assert_eq!(state.last_outcome.as_deref(), Some("quiet_empty"));
}

#[test]
fn s2_quiet_seven_day_gap_and_absent_day_dir_decays_deterministically() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    fs::create_dir_all(words_dir(root)).unwrap();

    let seed = WordsLedger {
        version: 1,
        last_tended_day: Some("20261201".to_owned()),
        entries: vec![
            LedgerEntry {
                word: "maya".to_owned(),
                kind: WordKind::Person,
                importance: 0.88,
                first_seen: "20261120".to_owned(),
                last_seen: "20261201".to_owned(),
                days_seen: 7,
                history: vec![HistoryEvent {
                    day: "20261201".to_owned(),
                    score: 0.88,
                    event: "reinforced:high".to_owned(),
                }],
                entity_id: None,
                display: None,
            },
            LedgerEntry {
                word: "sourdough".to_owned(),
                kind: WordKind::Moment,
                importance: 0.38,
                first_seen: "20261201".to_owned(),
                last_seen: "20261201".to_owned(),
                days_seen: 1,
                history: vec![HistoryEvent {
                    day: "20261201".to_owned(),
                    score: 0.38,
                    event: "added:low".to_owned(),
                }],
                entity_id: None,
                display: None,
            },
        ],
    };
    fs::write(ledger_path(root), serde_json::to_vec(&seed).unwrap()).unwrap();
    fs::write(
        current_path(root),
        serde_json::to_vec(&project_current_words(&seed)).unwrap(),
    )
    .unwrap();
    fs::write(
        state_path(root),
        serde_json::to_vec(&WordsState {
            version: 1,
            last_tended_day: Some("20261201".to_owned()),
            last_attempted_day: Some("20261201".to_owned()),
            last_outcome: Some("ok".to_owned()),
            ..WordsState::default()
        })
        .unwrap(),
    )
    .unwrap();

    // No chronicle/20261208 directory exists at all.
    let now: Timestamp = "2026-12-09T15:00:00Z".parse().unwrap();
    assert_eq!(
        plan_post_discovery_action(root, now, false),
        PostDiscoveryAction::QuietTick
    );

    let outcome = run_quiet_tick(root, now, false, &|| Ok(())).unwrap();
    assert_eq!(
        outcome,
        RefreshOutcome::Tended {
            days: vec!["20261208".to_owned()],
            model_calls: 0
        }
    );

    let updated: WordsLedger =
        serde_json::from_slice(&fs::read(ledger_path(root)).unwrap()).unwrap();
    assert_eq!(updated.last_tended_day.as_deref(), Some("20261208"));
    assert_eq!(updated.entries.len(), 1);
    assert_eq!(updated.entries[0].word, "maya");
    // Independent check: half_life(7) = 4 + 24*(1 - exp(-6/4)) ~= 22.64488d;
    // 0.88 * 0.5^(7 / 22.64488) ~= 0.7103.
    assert!(
        (updated.entries[0].importance - 0.7103_f64).abs() < 1e-4,
        "expected ~0.7103, got {}",
        updated.entries[0].importance
    );
    assert!(half_life_days(7) > half_life_days(1));
    assert_eq!(updated.entries[0].history.last().unwrap().event, "decayed");

    let words: Vec<String> =
        serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
    assert_eq!(words, vec!["maya"]);
}

#[test]
fn s3_glow_only_verifies_receipt_owner_deleted_and_feature_forwarding() {
    const {
        assert!(
            solstone_core_segment::glow::ENABLED,
            "solstone-core-talent-runtime --features glow-dev must forward solstone-core-format/glow-dev"
        );
    }
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();

    write_glow_segment(
        root,
        "20261202",
        "phone_glow",
        "073000_30",
        "11111111-1111-4111-8111-111111111111",
        "Sat on the cedar porch at sunrise with Luna listening to wind in the pines.",
        Some("Feeling grounded and peaceful about our autumn garden."),
        true,
        false,
    );
    write_glow_segment(
        root,
        "20261202",
        "phone_glow",
        "083000_30",
        "22222222-2222-4222-8222-222222222222",
        "unreceipted-secret-phrase",
        None,
        false,
        false,
    );
    write_glow_segment(
        root,
        "20261202",
        "phone_glow",
        "093000_30",
        "33333333-3333-4333-8333-333333333333",
        "deleted-secret-phrase",
        None,
        true,
        true,
    );

    let captured: Arc<Mutex<Option<GenerateRequest>>> = Arc::new(Mutex::new(None));
    let cap_ref = Arc::clone(&captured);
    let now: Timestamp = "2026-12-03T15:00:00Z".parse().unwrap();

    let outcome = refresh_for_day_with_executor(
        root,
        "20261202",
        now,
        &move |req: &GenerateRequest| {
            *cap_ref.lock().unwrap() = Some(req.clone());
            generated_ok(
                json!({
                    "words": [
                        {"word": "luna", "importance": "high", "kind": "person"},
                        {"word": "cedar porch", "importance": "high", "kind": "moment"},
                        {"word": "autumn garden", "importance": "high", "kind": "theme"}
                    ],
                    "refine": [],
                    "drop": []
                })
                .to_string(),
            )
        },
        &|| Ok(()),
    )
    .unwrap();

    assert_eq!(
        outcome,
        RefreshOutcome::Tended {
            days: vec!["20261202".to_owned()],
            model_calls: 1
        }
    );

    let req = captured.lock().unwrap().clone().unwrap();
    assert_eq!(req.context, PRIVATE_GLOW_WORDS_CONTEXT);
    let sys = req.system_instruction.as_deref().unwrap();
    assert!(sys.contains("Samantha Lee"));
    assert!(!sys.contains("{owner_name}"));

    let body = request_text(&req);
    assert!(body.contains("## Today's Glow Captures (Highest Priority)"));
    assert!(body.contains("cedar porch"));
    assert!(body.contains("autumn garden"));
    assert!(!body.contains("unreceipted-secret-phrase"));
    assert!(!body.contains("deleted-secret-phrase"));

    let words: Vec<String> =
        serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
    assert_eq!(words, vec!["autumn garden", "cedar porch", "luna"]);
}

#[test]
fn s4_body_health_real_day_faces_and_body_hidden_days() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    setup_body_records_day(root, "20261203");
    write_experience(
        root,
        "personal",
        "20261203",
        json!({
            "id": "exp_20261203_1",
            "primary_facet": "personal",
            "anchor_day": "20261203",
            "started_at": "2026-12-03T08:00:00-07:00",
            "ended_at": "2026-12-03T09:15:00-07:00",
            "title": "Morning loop at Chautauqua",
            "summary": "Headed out early for a crisp trail run in Boulder, then stretched and grabbed chamomile tea at home.",
            "locations": ["Boulder, Colorado"]
        }),
    );

    let captured_body: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let cap_ref = Arc::clone(&captured_body);
    let now: Timestamp = "2026-12-04T15:00:00Z".parse().unwrap();

    refresh_for_day_with_executor(
        root,
        "20261203",
        now,
        &move |req: &GenerateRequest| {
            *cap_ref.lock().unwrap() = request_text(req);
            generated_ok(
                json!({
                    "words": [
                        {"word": "deep sleep", "importance": "medium", "kind": "health"},
                        {"word": "trail run", "importance": "medium", "kind": "health"},
                        {"word": "evening yoga", "importance": "medium", "kind": "health"},
                        {"word": "chamomile tea", "importance": "low", "kind": "moment"},
                        {"word": "boulder", "importance": "medium", "kind": "place"},
                        {"word": "148 bpm", "importance": "medium", "kind": "health"},
                        {"word": "7.8 hours", "importance": "medium", "kind": "health"},
                        {"word": "118 min", "importance": "medium", "kind": "health"}
                    ],
                    "refine": [],
                    "drop": []
                })
                .to_string(),
            )
        },
        &|| Ok(()),
    )
    .unwrap();

    let body_prompt = captured_body.lock().unwrap().clone();
    assert!(body_prompt.contains("## Body & Health Rhythms Today"));
    assert!(body_prompt.contains("- deep sleep"));
    assert!(body_prompt.contains("- trail run"));
    assert!(body_prompt.contains("- evening yoga"));
    for forbidden_num in ["148", "7.8", "118", "5.4", "94"] {
        assert!(
            !body_prompt.contains(forbidden_num),
            "body prompt leaked numeric telemetry: {forbidden_num}"
        );
    }

    let words: Vec<String> =
        serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
    let set: BTreeSet<String> = words.into_iter().collect();
    assert!(set.contains("deep sleep"));
    assert!(set.contains("trail run"));
    assert!(set.contains("evening yoga"));
    assert!(set.contains("boulder"));
    assert!(!set.iter().any(|w| w.chars().any(|c| c.is_ascii_digit())));

    // Now verify body_hidden_days hides Body & Health ONLY without skipping the whole day.
    let hidden_dir = init_journal("Samantha Lee", json!({}));
    let hroot = hidden_dir.path();
    setup_body_records_day(hroot, "20261203");
    write_experience(
        hroot,
        "personal",
        "20261203",
        json!({
            "id": "exp_20261203_2",
            "primary_facet": "personal",
            "anchor_day": "20261203",
            "started_at": "2026-12-03T10:00:00-07:00",
            "ended_at": "2026-12-03T11:00:00-07:00",
            "title": "Chautauqua coffee",
            "summary": "Shared chamomile tea in Boulder.",
            "locations": ["Boulder, Colorado"]
        }),
    );
    // Also place a personal-facet source:"body" activity carrying numeric title/description
    // to prove raw_acts never bypasses day_faces, body_hidden_days, or telemetry stripping.
    write_activity(
        hroot,
        "personal",
        "20261203",
        json!({
            "id": "body_personal_leak_probe",
            "source": "body",
            "activity": "workout",
            "title": "Hidden run 167 bpm 9.4 km",
            "description": "Heart rate 167 bpm over 9.4 km secret-body-leak"
        }),
    );
    let hidden_path =
        hroot.join(solstone_core_format::content::body_hidden_days::HIDDEN_DAYS_RELATIVE_PATH);
    fs::create_dir_all(hidden_path.parent().unwrap()).unwrap();
    fs::write(hidden_path, r#"{"days":["20261203"]}"#).unwrap();

    let owner = OwnerContext::load(hroot);
    let catalog = load_entity_catalog(hroot, &owner);
    let ctx = gather_day_context(hroot, "20261203", &WordsLedger::default(), &catalog, &owner);
    assert!(ctx.has_today_content);
    assert!(!ctx.today_text.contains("## Body & Health Rhythms Today"));
    assert!(!ctx.today_text.contains("secret-body-leak"));
    assert!(!ctx.today_text.contains("167 bpm"));
    assert!(ctx.today_text.contains("## Today's Lived Experiences"));
    assert!(ctx.today_text.contains("Chautauqua coffee"));
}

#[test]
fn s5_ops_stress_tv_muted_and_negative_twins() {
    let dir = init_journal("Daniel Park", json!({}));
    let root = dir.path();

    write_entity(
        root,
        "daniel-park",
        json!({"name": "Daniel Park", "type": "Person", "is_principal": true}),
        Some("Journal owner"),
    );
    // Distinct non-owner Person whose first name phonetically overlaps owner "Daniel"
    write_entity(
        root,
        "danielle-ross",
        json!({"name": "Danielle", "type": "Person", "description": "Close friend and ceramics partner."}),
        Some("Close friend and ceramics partner."),
    );
    write_entity(
        root,
        "maya-lin",
        json!({"name": "Maya Lin", "type": "Person", "description": "Close friend from the park."}),
        Some("Close friend from the park."),
    );
    write_entity(
        root,
        "commander-sisko",
        json!({"name": "Commander Sisko", "type": "Person", "description": "Fictional television character."}),
        None,
    );
    write_entity(
        root,
        "alpha-vc",
        json!({"name": "Alpha VC", "type": "Organization", "description": "Venture capital startup accelerator."}),
        None,
    );

    write_facet(root, "work", "Work", false);
    write_facet(root, "muted_ops", "Muted Ops", true);
    write_facet(root, "bluesky", "Bluesky", false);

    // Muted facet and bluesky feed must be ignored.
    write_experience(
        root,
        "muted_ops",
        "20261204",
        json!({
            "id": "exp_muted",
            "primary_facet": "muted_ops",
            "anchor_day": "20261204",
            "started_at": "2026-12-04T09:00:00-07:00",
            "ended_at": "2026-12-04T10:00:00-07:00",
            "title": "Muted secret picnic",
            "summary": "muted-secret-token under the trees."
        }),
    );
    write_activity(
        root,
        "bluesky",
        "20261204",
        json!({
            "id": "bsky_1",
            "stream": "social_bluesky",
            "activity": "social",
            "description": "bluesky-feed-noise post"
        }),
    );

    // Ops, stress, TV/media, and retail storefront noise.
    write_experience(
        root,
        "work",
        "20261204",
        json!({
            "id": "exp_ops",
            "primary_facet": "work",
            "anchor_day": "20261204",
            "started_at": "2026-12-04T10:00:00-07:00",
            "ended_at": "2026-12-04T11:00:00-07:00",
            "title": "Project Management Dashboard Review",
            "summary": "Reviewed burn rate and approved invoice #88412 before deadline.",
            "locations": ["Micro Center, Denver"]
        }),
    );
    write_activity(
        root,
        "personal",
        "20261204",
        json!({
            "id": "tv_1",
            "stream": "watch_audio",
            "activity": "media",
            "playback": true,
            "description": "Watched reality tv show episode with contestant drama and NFL highlights.",
            "participation": [{"name": "Commander Sisko", "role": "heard"}]
        }),
    );

    // Calm personal moment carrying negative twins: Danielle, Maya, café, árbol, San Francisco Bay.
    write_experience(
        root,
        "personal",
        "20261204",
        json!({
            "id": "exp_calm",
            "primary_facet": "personal",
            "anchor_day": "20261204",
            "started_at": "2026-12-04T16:00:00-07:00",
            "ended_at": "2026-12-04T17:30:00-07:00",
            "title": "Afternoon café walk",
            "summary": "Walked with Danielle and Maya beside the old árbol near San Francisco Bay and shared café cortados while Danyel took photos.",
            "locations": ["San Francisco Bay, California", "Micro Center"]
        }),
    );
    write_activity(
        root,
        "personal",
        "20261204",
        json!({
            "id": "calm_1",
            "stream": "watch_audio",
            "activity": "social",
            "description": "Talked with Danielle and Maya at the café about pottery.",
            "participation": [
                {"name": "Danielle", "role": "attendee"},
                {"name": "Maya Lin", "role": "attendee"},
                {"name": "Danyel", "role": "heard"}
            ]
        }),
    );

    let captured: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let cap_ref = Arc::clone(&captured);
    let now: Timestamp = "2026-12-05T15:00:00Z".parse().unwrap();

    refresh_for_day_with_executor(
        root,
        "20261204",
        now,
        &move |req: &GenerateRequest| {
            *cap_ref.lock().unwrap() = request_text(req);
            generated_ok(
                json!({
                    "words": [
                        {"word": "danielle", "importance": "high", "kind": "person"},
                        {"word": "maya", "importance": "high", "kind": "person"},
                        {"word": "café", "importance": "low", "kind": "moment"},
                        {"word": "árbol", "importance": "low", "kind": "moment"},
                        {"word": "san francisco bay", "importance": "medium", "kind": "place"},
                        {"word": "danyel", "importance": "high", "kind": "person"},
                        {"word": "daniel", "importance": "high", "kind": "person"},
                        {"word": "micro center", "importance": "low", "kind": "place"},
                        {"word": "commander sisko", "importance": "medium", "kind": "person"},
                        {"word": "invoice #88412", "importance": "medium", "kind": "theme"},
                        {"word": "build-94", "importance": "medium", "kind": "theme"},
                        {"word": "4b", "importance": "low", "kind": "theme"},
                        {"word": "phantom ungrounded", "importance": "medium", "kind": "moment"}
                    ],
                    "refine": [],
                    "drop": []
                })
                .to_string(),
            )
        },
        &|| Ok(()),
    )
    .unwrap();

    let prompt_body = captured.lock().unwrap().clone();
    assert!(!prompt_body.contains("muted-secret-token"));
    assert!(!prompt_body.contains("bluesky-feed-noise"));
    assert!(!prompt_body.contains("invoice #88412"));
    assert!(!prompt_body.contains("Commander Sisko"));
    assert!(!prompt_body.contains("Micro Center"));
    assert!(prompt_body.contains("Danielle"));
    assert!(prompt_body.contains("Maya"));

    let words: BTreeSet<String> =
        serde_json::from_slice::<Vec<String>>(&fs::read(current_path(root)).unwrap())
            .unwrap()
            .into_iter()
            .collect();
    let expected: BTreeSet<String> = ["danielle", "maya", "café", "árbol", "san francisco bay"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert_eq!(words, expected);

    // Principal owner entity must never enter personal_circle or person_descs.
    let owner_s5 = OwnerContext::load(root);
    let catalog_s5 = load_entity_catalog(root, &owner_s5);
    assert!(!catalog_s5.personal_circle.contains("daniel"));
    assert!(!catalog_s5.personal_circle.contains("daniel park"));
    assert!(!catalog_s5.person_descs.contains_key("daniel"));
    assert!(!catalog_s5.person_descs.contains_key("daniel park"));
}

#[test]
fn s6_planted_noise_ambiguous_names_refine_and_protected_drop() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();

    write_entity(
        root,
        "maya-lin",
        json!({"name": "Maya Lin", "type": "Person", "description": "Close hiking friend."}),
        Some("Close hiking friend."),
    );
    write_entity(
        root,
        "alex-rivera",
        json!({"name": "Alex Rivera", "type": "Person", "description": "Neighbor and trail partner."}),
        Some("Neighbor and trail partner."),
    );
    write_entity(
        root,
        "alex-chen",
        json!({"name": "Alex Chen", "type": "Person", "description": "Cello teacher and orchestra friend."}),
        Some("Cello teacher and orchestra friend."),
    );
    write_entity(
        root,
        "solstone",
        json!({
            "name": "Solstone",
            "type": "Project",
            "description": "Personal journal and memory project.",
            "aka": ["soulstone"]
        }),
        None,
    );
    write_entity(
        root,
        "barnes-noble",
        json!({
            "name": "Barnes & Noble",
            "type": "Place",
            "description": "Warm local bookstore where we browse novels on rainy Sundays."
        }),
        None,
    );

    fs::create_dir_all(words_dir(root)).unwrap();
    let seed = WordsLedger {
        version: 1,
        last_tended_day: Some("20261204".to_owned()),
        entries: vec![
            LedgerEntry {
                word: "invoice #05968".to_owned(),
                kind: WordKind::Theme,
                importance: 0.62,
                first_seen: "20261204".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 1,
                history: vec![],
                entity_id: None,
                display: None,
            },
            LedgerEntry {
                word: "build-62".to_owned(),
                kind: WordKind::Theme,
                importance: 0.62,
                first_seen: "20261204".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 1,
                history: vec![],
                entity_id: None,
                display: None,
            },
            LedgerEntry {
                word: "deadline".to_owned(),
                kind: WordKind::Theme,
                importance: 0.62,
                first_seen: "20261204".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 1,
                history: vec![],
                entity_id: None,
                display: None,
            },
            LedgerEntry {
                word: "soulstone".to_owned(),
                kind: WordKind::Theme,
                importance: 0.65,
                first_seen: "20261202".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 2,
                history: vec![],
                entity_id: None,
                display: None,
            },
            LedgerEntry {
                word: "brains and noble".to_owned(),
                kind: WordKind::Place,
                importance: 0.50,
                first_seen: "20261204".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 1,
                history: vec![],
                entity_id: None,
                display: None,
            },
            LedgerEntry {
                word: "palm springs".to_owned(),
                kind: WordKind::Place,
                importance: 0.55,
                first_seen: "20261202".to_owned(),
                last_seen: "20261203".to_owned(),
                days_seen: 2,
                history: vec![],
                entity_id: None,
                display: None,
            },
            LedgerEntry {
                word: "sourdough".to_owned(),
                kind: WordKind::Moment,
                importance: 0.45,
                first_seen: "20261204".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 1,
                history: vec![],
                entity_id: None,
                display: None,
            },
            LedgerEntry {
                word: "chamomille".to_owned(),
                kind: WordKind::Moment,
                importance: 0.50,
                first_seen: "20261201".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 2,
                history: vec![HistoryEvent {
                    day: "20261201".to_owned(),
                    score: 0.50,
                    event: "added:low".to_owned(),
                }],
                entity_id: None,
                display: None,
            },
        ],
    };
    fs::write(ledger_path(root), serde_json::to_vec(&seed).unwrap()).unwrap();
    fs::write(current_path(root), b"[]").unwrap();
    fs::write(
        state_path(root),
        serde_json::to_vec(&WordsState {
            version: 1,
            last_tended_day: Some("20261204".to_owned()),
            last_attempted_day: Some("20261204".to_owned()),
            last_outcome: Some("ok".to_owned()),
            ..WordsState::default()
        })
        .unwrap(),
    )
    .unwrap();

    write_experience(
        root,
        "personal",
        "20261205",
        json!({
            "id": "exp_music",
            "primary_facet": "personal",
            "anchor_day": "20261205",
            "started_at": "2026-12-05T17:00:00-07:00",
            "ended_at": "2026-12-05T19:00:00-07:00",
            "title": "Evening chamber music and tea",
            "summary": "Practiced cello with Alex Chen in the afternoon, then met Alex Rivera and Maya for ginger tea and roasted chestnuts.",
            "locations": ["Denver, Colorado"]
        }),
    );
    write_activity(
        root,
        "personal",
        "20261205",
        json!({
            "id": "a_music",
            "stream": "watch_audio",
            "activity": "social",
            "description": "Shared ginger tea and roasted chestnuts with Maya Lin, Alex Rivera, and Alex Chen.",
            "participation": [
                {"name": "Maya Lin", "role": "attendee"},
                {"name": "Alex Rivera", "role": "attendee"},
                {"name": "Alex Chen", "role": "attendee"}
            ]
        }),
    );

    let captured: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let cap_ref = Arc::clone(&captured);
    let now: Timestamp = "2026-12-06T15:00:00Z".parse().unwrap();

    refresh_for_day_with_executor(
        root,
        "20261205",
        now,
        &move |req: &GenerateRequest| {
            *cap_ref.lock().unwrap() = request_text(req);
            generated_ok(
                json!({
                    "words": [
                        {"word": "maya lin", "importance": "high", "kind": "person"},
                        {"word": "alex rivera", "importance": "medium", "kind": "person"},
                        {"word": "alex chen", "importance": "medium", "kind": "person"},
                        {"word": "ginger tea", "importance": "low", "kind": "moment"},
                        {"word": "roasted chestnuts", "importance": "low", "kind": "moment"}
                    ],
                    "refine": [
                        {"from": "chamomille", "to": "chamomile"},
                        {"from": "brains and noble", "to": "barnes & noble"}
                    ],
                    "drop": ["palm springs", "sourdough"]
                })
                .to_string(),
            )
        },
        &|| Ok(()),
    )
    .unwrap();

    let prompt_body = captured.lock().unwrap().clone();
    assert!(prompt_body.contains("- Alex Rivera (interacted) [ambiguous: use full name]"));
    assert!(prompt_body.contains("- Alex Chen (interacted) [ambiguous: use full name]"));
    assert!(prompt_body.contains("- Maya (interacted):"));

    // Ambiguous bare first name must not carry an arbitrary entity's bio in person_descs.
    let owner_s6 = OwnerContext::load(root);
    let catalog_s6 = load_entity_catalog(root, &owner_s6);
    assert!(!catalog_s6.person_descs.contains_key("alex"));
    assert!(catalog_s6.person_descs.contains_key("alex rivera"));
    assert!(catalog_s6.person_descs.contains_key("alex chen"));

    let updated: WordsLedger =
        serde_json::from_slice(&fs::read(ledger_path(root)).unwrap()).unwrap();
    let by_word: std::collections::BTreeMap<String, &LedgerEntry> = updated
        .entries
        .iter()
        .map(|e| (e.word.clone(), e))
        .collect();

    assert!(!by_word.contains_key("invoice #05968"));
    assert!(!by_word.contains_key("build-62"));
    assert!(!by_word.contains_key("deadline"));
    assert!(!by_word.contains_key("soulstone"));
    assert!(by_word.contains_key("solstone")); // deterministic safe typo alias
    assert!(!by_word.contains_key("brains and noble"));
    assert!(by_word.contains_key("barnes & noble")); // model refine preserved place
    assert!(by_word.contains_key("palm springs")); // days_seen >= 2 protected from drop
    assert!(!by_word.contains_key("sourdough")); // days_seen == 1 dropped
    assert!(by_word.contains_key("maya")); // unambiguous collapsed to warm first name
    assert!(by_word.contains_key("alex rivera")); // ambiguous kept full
    assert!(by_word.contains_key("alex chen")); // ambiguous kept full
    let chamomile = by_word.get("chamomile").expect("refined chamomile");
    assert_eq!(chamomile.first_seen, "20261201");
    assert!(
        chamomile
            .history
            .iter()
            .any(|h| h.event == "refined:chamomille")
    );
}

#[test]
fn oversized_context_trims_under_24k_while_preserving_priority_sections() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();

    write_glow_segment(
        root,
        "20261206",
        "phone_glow",
        "070000_20",
        "44444444-4444-4444-8444-444444444444",
        "Quiet morning skylight over cedar tea table.",
        None,
        true,
        false,
    );
    setup_body_records_day(root, "20261206");

    let filler =
        "Shared warm stories about autumn gardening and handmade ceramics beside the river. "
            .repeat(12);
    for i in 0..35 {
        write_experience(
            root,
            "personal",
            "20261206",
            json!({
                "id": format!("exp_{i}"),
                "primary_facet": "personal",
                "anchor_day": "20261206",
                "started_at": format!("2026-12-06T{:02}:00:00-07:00", i % 24),
                "ended_at": format!("2026-12-06T{:02}:30:00-07:00", i % 24),
                "title": format!("Long warm afternoon chapter {i}"),
                "summary": filler,
                "locations": ["Boulder, Colorado"]
            }),
        );
    }
    for i in 0..14 {
        write_activity(
            root,
            "personal",
            "20261206",
            json!({
                "id": format!("act_{i}"),
                "stream": "watch_audio",
                "activity": "social",
                "description": format!("Warm conversation #{i} with Maya about {}", "sunlit tea ".repeat(25)),
                "participation": [{"name": "Maya", "role": "attendee"}]
            }),
        );
    }
    for i in 0..10 {
        write_activity(
            root,
            "personal",
            "20261206",
            json!({
                "id": format!("photo_{i}"),
                "stream": "photos",
                "activity": "photo",
                "description": format!("Warm sunlit garden frame #{i} showing {}", "wildflowers ".repeat(25))
            }),
        );
    }

    let mut entries = Vec::new();
    for i in 0..80 {
        entries.push(LedgerEntry {
            word: format!("anchorword{}", (b'a' + (i % 26) as u8) as char).repeat(1)
                + &format!(" {}", i),
            kind: WordKind::Theme,
            importance: 0.85 - (i as f64 * 0.005),
            first_seen: "20261120".to_owned(),
            last_seen: "20261205".to_owned(),
            days_seen: 6,
            history: vec![],
            entity_id: None,
            display: None,
        });
    }
    entries[0].word = "topanchor".to_owned();
    entries[0].importance = 0.95;

    let ledger = WordsLedger {
        version: 1,
        last_tended_day: Some("20261205".to_owned()),
        entries,
    };

    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    let ctx = gather_day_context(root, "20261206", &ledger, &catalog, &owner);

    assert!(
        ctx.full_context.len() <= MAX_CONTEXT_BYTES,
        "trimmed context {} exceeded {}",
        ctx.full_context.len(),
        MAX_CONTEXT_BYTES
    );
    assert!(
        ctx.full_context
            .contains("Quiet morning skylight over cedar tea table.")
    );
    assert!(ctx.full_context.contains("## Body & Health Rhythms Today"));
    assert!(ctx.full_context.contains("## Places Visited Today"));
    assert!(
        ctx.full_context
            .contains("## People in Today's Interactions")
    );
    assert!(ctx.full_context.contains("topanchor"));
}

#[test]
fn lifecycle_backoff_refusal_crash_recovery_corrupt_ledger_upgrade_cold_start_and_backfill() {
    // A. Failed first run leaves words/ absent, backs off 15 min, then succeeds.
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        write_experience(
            root,
            "personal",
            "20261205",
            json!({
                "id": "e1",
                "primary_facet": "personal",
                "anchor_day": "20261205",
                "started_at": "2026-12-05T10:00:00-07:00",
                "ended_at": "2026-12-05T11:00:00-07:00",
                "title": "Coffee with Maya",
                "summary": "Shared lavender tea with Maya in Boulder."
            }),
        );
        let t0: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let err = refresh_for_day_with_executor(
            root,
            "20261205",
            t0,
            &|_: &GenerateRequest| refused_response("transient provider timeout"),
            &|| Ok(()),
        )
        .unwrap_err();
        assert!(!err.contains("lavender"));
        assert!(!words_dir(root).exists());

        let calls = Arc::new(AtomicUsize::new(0));
        let calls_ref = Arc::clone(&calls);
        let t_soon = Timestamp::from_millisecond(t0.as_millisecond() + 60_000).unwrap();
        let backoff = refresh_for_day_with_executor(
            root,
            "20261205",
            t_soon,
            &move |_: &GenerateRequest| {
                calls_ref.fetch_add(1, Ordering::SeqCst);
                generated_ok("{}")
            },
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(backoff, RefreshOutcome::BackoffActive);
        assert_eq!(calls.load(Ordering::SeqCst), 0);

        let t_after =
            Timestamp::from_millisecond(t0.as_millisecond() + FAILURE_BACKOFF_MS + 1_000).unwrap();
        let ok = refresh_for_day_with_executor(
            root,
            "20261205",
            t_after,
            &|_: &GenerateRequest| {
                generated_ok(
                    json!({
                        "words": [{"word": "lavender tea", "importance": "medium", "kind": "moment"}],
                        "refine": [],
                        "drop": []
                    })
                    .to_string(),
                )
            },
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(
            ok,
            RefreshOutcome::Tended {
                days: vec!["20261205".to_owned()],
                model_calls: 1
            }
        );

        // B. Subsequent refusal preserves existing ledger.json and current.json byte-for-byte.
        let saved_ledger = fs::read(ledger_path(root)).unwrap();
        let saved_current = fs::read(current_path(root)).unwrap();
        write_experience(
            root,
            "personal",
            "20261206",
            json!({
                "id": "e2",
                "primary_facet": "personal",
                "anchor_day": "20261206",
                "started_at": "2026-12-06T10:00:00-07:00",
                "ended_at": "2026-12-06T11:00:00-07:00",
                "title": "Sunday hike",
                "summary": "Hiked under golden aspens."
            }),
        );
        let t_next: Timestamp = "2026-12-07T12:00:00Z".parse().unwrap();
        assert!(
            refresh_for_day_with_executor(
                root,
                "20261206",
                t_next,
                &|_: &GenerateRequest| refused_response("rate limit"),
                &|| Ok(()),
            )
            .is_err()
        );
        assert_eq!(fs::read(ledger_path(root)).unwrap(), saved_ledger);
        assert_eq!(fs::read(current_path(root)).unwrap(), saved_current);
    }

    // C. Crash recovery: ledger.last_tended_day > state.last_tended_day re-projects without inference.
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        fs::create_dir_all(words_dir(root)).unwrap();
        let crashed_ledger = WordsLedger {
            version: 1,
            last_tended_day: Some("20261205".to_owned()),
            entries: vec![LedgerEntry {
                word: "pinecone".to_owned(),
                kind: WordKind::Moment,
                importance: 0.72,
                first_seen: "20261205".to_owned(),
                last_seen: "20261205".to_owned(),
                days_seen: 1,
                history: vec![],
                entity_id: None,
                display: None,
            }],
        };
        fs::write(
            ledger_path(root),
            serde_json::to_vec(&crashed_ledger).unwrap(),
        )
        .unwrap();
        fs::write(current_path(root), br#"["stale"]"#).unwrap();
        fs::write(
            state_path(root),
            serde_json::to_vec(&WordsState {
                version: 1,
                last_tended_day: Some("20261204".to_owned()),
                ..WordsState::default()
            })
            .unwrap(),
        )
        .unwrap();

        let calls = Arc::new(AtomicUsize::new(0));
        let calls_ref = Arc::clone(&calls);
        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let outcome = refresh_for_day_with_executor(
            root,
            "20261205",
            now,
            &move |_: &GenerateRequest| {
                calls_ref.fetch_add(1, Ordering::SeqCst);
                generated_ok("{}")
            },
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(
            outcome,
            RefreshOutcome::RecoveredProjection {
                day: "20261205".to_owned()
            }
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        let words: Vec<String> =
            serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
        assert_eq!(words, vec!["pinecone"]);
    }

    // D. Corrupt ledger.json preserves valid current.json on quiet day and recovers on non-quiet day.
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        fs::create_dir_all(words_dir(root)).unwrap();
        fs::write(ledger_path(root), b"{corrupt sentinel-ledger-secret").unwrap();
        fs::write(current_path(root), br#"["preserved"]"#).unwrap();

        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let quiet = refresh_for_day_with_executor(
            root,
            "20261205",
            now,
            &|_: &GenerateRequest| panic!("must not call model on quiet day"),
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(quiet, RefreshOutcome::QuietNoData);
        assert_eq!(fs::read(current_path(root)).unwrap(), br#"["preserved"]"#);

        write_experience(
            root,
            "personal",
            "20261205",
            json!({
                "id": "e_rec",
                "primary_facet": "personal",
                "anchor_day": "20261205",
                "started_at": "2026-12-05T10:00:00-07:00",
                "ended_at": "2026-12-05T11:00:00-07:00",
                "title": "Sunlit walk",
                "summary": "Walked under cedar pines."
            }),
        );
        let recovered = refresh_for_day_with_executor(
            root,
            "20261205",
            now,
            &|_: &GenerateRequest| {
                generated_ok(
                    json!({
                        "words": [{"word": "cedar pines", "importance": "medium", "kind": "moment"}],
                        "refine": [],
                        "drop": []
                    })
                    .to_string(),
                )
            },
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(
            recovered,
            RefreshOutcome::Tended {
                days: vec!["20261205".to_owned()],
                model_calls: 1
            }
        );
        let words: Vec<String> =
            serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
        assert_eq!(words, vec!["cedar pines"]);
    }

    // E. Corrupt words-state.json recovers last_tended_day from valid ledger.json.
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        fs::create_dir_all(words_dir(root)).unwrap();
        let valid_ledger = WordsLedger {
            version: 1,
            last_tended_day: Some("20261205".to_owned()),
            entries: vec![],
        };
        fs::write(
            ledger_path(root),
            serde_json::to_vec(&valid_ledger).unwrap(),
        )
        .unwrap();
        fs::write(current_path(root), b"[]").unwrap();
        fs::write(state_path(root), b"not-json").unwrap();
        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        assert_eq!(
            refresh_for_day_with_executor(
                root,
                "20261205",
                now,
                &|_: &GenerateRequest| panic!("already tended via ledger"),
                &|| Ok(()),
            )
            .unwrap(),
            RefreshOutcome::UpToDate
        );
    }

    // F. Legacy upgrade (existing words/current.json + words-day, no ledger.json).
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        fs::create_dir_all(words_dir(root)).unwrap();
        fs::write(current_path(root), br#"["oldword"]"#).unwrap();
        fs::write(root.join("config/glow/words-day"), b"20261204").unwrap();
        write_experience(
            root,
            "personal",
            "20261205",
            json!({
                "id": "e_upg",
                "primary_facet": "personal",
                "anchor_day": "20261205",
                "started_at": "2026-12-05T10:00:00-07:00",
                "ended_at": "2026-12-05T11:00:00-07:00",
                "title": "Morning espresso",
                "summary": "Quiet espresso on the porch."
            }),
        );
        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let ok = refresh_for_day_with_executor(
            root,
            "20261205",
            now,
            &|_: &GenerateRequest| {
                generated_ok(
                    json!({
                        "words": [{"word": "espresso", "importance": "medium", "kind": "moment"}],
                        "refine": [],
                        "drop": []
                    })
                    .to_string(),
                )
            },
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(
            ok,
            RefreshOutcome::Tended {
                days: vec!["20261205".to_owned()],
                model_calls: 1
            }
        );
        assert!(ledger_path(root).is_file());
        let words: Vec<String> =
            serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
        assert_eq!(words, vec!["espresso"]);
    }

    // G. Cold start on 5-day mature journal seeds at most 3 recent closed days incrementally.
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        for (idx, day) in ["20261201", "20261202", "20261203", "20261204", "20261205"]
            .iter()
            .enumerate()
        {
            write_experience(
                root,
                "personal",
                day,
                json!({
                    "id": format!("e_{idx}"),
                    "primary_facet": "personal",
                    "anchor_day": day,
                    "started_at": format!("{}-{}-{}T10:00:00-07:00", &day[0..4], &day[4..6], &day[6..8]),
                    "ended_at": format!("{}-{}-{}T11:00:00-07:00", &day[0..4], &day[4..6], &day[6..8]),
                    "title": format!("Garden day {day}"),
                    "summary": format!("Tended cedar herbs on day {day} with bloom{idx}.")
                }),
            );
        }
        let seen_days: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let seen_ref = Arc::clone(&seen_days);
        let t0: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();

        // Fail on the 2nd cold-start day (20261204).
        let err = refresh_for_day_with_executor(
            root,
            "20261205",
            t0,
            &move |req: &GenerateRequest| {
                let text = request_text(req);
                let day = if text.contains("2026-12-03") {
                    "20261203"
                } else if text.contains("2026-12-04") {
                    "20261204"
                } else {
                    "20261205"
                };
                seen_ref.lock().unwrap().push(day.to_owned());
                if day == "20261204" {
                    return refused_response("simulated mid-seed failure");
                }
                generated_ok(
                    json!({
                        "words": [{"word": "cedar herbs", "importance": "medium", "kind": "moment"}],
                        "refine": [],
                        "drop": []
                    })
                    .to_string(),
                )
            },
            &|| Ok(()),
        );
        assert!(err.is_err());
        assert_eq!(*seen_days.lock().unwrap(), vec!["20261203", "20261204"]);
        let mid_state: WordsState =
            serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
        assert_eq!(mid_state.last_tended_day.as_deref(), Some("20261203"));

        // Resume after backoff: must tend ONLY 20261204 and 20261205 (no repeat of 20261203!).
        seen_days.lock().unwrap().clear();
        let seen_ref2 = Arc::clone(&seen_days);
        let t_after =
            Timestamp::from_millisecond(t0.as_millisecond() + FAILURE_BACKOFF_MS + 1_000).unwrap();
        let resumed = refresh_for_day_with_executor(
            root,
            "20261205",
            t_after,
            &move |req: &GenerateRequest| {
                let text = request_text(req);
                let day = if text.contains("2026-12-04") {
                    "20261204"
                } else {
                    "20261205"
                };
                seen_ref2.lock().unwrap().push(day.to_owned());
                generated_ok(
                    json!({
                        "words": [{"word": "cedar herbs", "importance": "medium", "kind": "moment"}],
                        "refine": [],
                        "drop": []
                    })
                    .to_string(),
                )
            },
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(
            resumed,
            RefreshOutcome::Tended {
                days: vec!["20261204".to_owned(), "20261205".to_owned()],
                model_calls: 2
            }
        );
        assert_eq!(*seen_days.lock().unwrap(), vec!["20261204", "20261205"]);
    }

    // H. Backfill immunity: refresh_after_daily for local_today - 30 days touches nothing.
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        let now: Timestamp = "2026-12-12T12:00:00Z".parse().unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let calls_ref = Arc::clone(&calls);
        let outcome = refresh_after_daily_with_executor(
            root,
            "20261112",
            now,
            &move |_: &GenerateRequest| {
                calls_ref.fetch_add(1, Ordering::SeqCst);
                generated_ok("{}")
            },
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(outcome, RefreshOutcome::UpToDate);
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert!(!state_path(root).exists());
        assert!(!words_dir(root).exists());
    }
}

#[test]
fn secrecy_tree_walk_and_log_capture_with_debug_log_talent_requests() {
    let capture = log_capture();
    // Other tests write to the same capture and read it back, so it is never emptied.
    let log_start = capture.messages.lock().unwrap().len();

    let dir = init_journal(
        "Samantha Lee",
        json!({"debug": {"log_talent_requests": true}}),
    );
    let root = dir.path();

    let sentinel_glow = "velvetlanternalpha";
    let sentinel_exp = "amberorchardbeta";
    let sentinel_bad_json = "cobaltwhispergamma";
    let sentinel_refusal = "silvermeadowdelta";
    let sentinel_corrupt = "crimsonharborepsilon";

    write_glow_segment(
        root,
        "20261207",
        "phone_glow",
        "073000_20",
        "55555555-5555-4555-8555-555555555555",
        &format!("Held a quiet {sentinel_glow} on the porch."),
        None,
        true,
        false,
    );
    write_experience(
        root,
        "personal",
        "20261207",
        json!({
            "id": "e_sec",
            "primary_facet": "personal",
            "anchor_day": "20261207",
            "started_at": "2026-12-07T10:00:00-07:00",
            "ended_at": "2026-12-07T11:00:00-07:00",
            "title": "Orchard afternoon",
            "summary": format!("Visited {sentinel_exp} at sunset.")
        }),
    );

    // Seed a corrupt ledger containing a sentinel.
    fs::create_dir_all(words_dir(root)).unwrap();
    fs::write(ledger_path(root), format!("{{bad {sentinel_corrupt}")).unwrap();
    fs::write(current_path(root), b"[]").unwrap();

    let t0: Timestamp = "2026-12-08T12:00:00Z".parse().unwrap();
    let err_bad = refresh_for_day_with_executor(
        root,
        "20261207",
        t0,
        &|_: &GenerateRequest| generated_ok(format!("not json {sentinel_bad_json}")),
        &|| Ok(()),
    )
    .unwrap_err();

    let t1 = Timestamp::from_millisecond(t0.as_millisecond() + FAILURE_BACKOFF_MS + 1_000).unwrap();
    let err_ref = refresh_for_day_with_executor(
        root,
        "20261207",
        t1,
        &|_: &GenerateRequest| refused_response(&format!("refused because {sentinel_refusal}")),
        &|| Ok(()),
    )
    .unwrap_err();

    let t2 = Timestamp::from_millisecond(t1.as_millisecond() + FAILURE_BACKOFF_MS + 1_000).unwrap();
    refresh_for_day_with_executor(
        root,
        "20261207",
        t2,
        &|_: &GenerateRequest| {
            generated_ok(
                json!({
                    "words": [
                        {"word": sentinel_glow, "importance": "high", "kind": "moment"},
                        {"word": sentinel_exp, "importance": "medium", "kind": "place"}
                    ],
                    "refine": [],
                    "drop": []
                })
                .to_string(),
            )
        },
        &|| Ok(()),
    )
    .unwrap();

    let sentinels = [
        sentinel_glow,
        sentinel_exp,
        sentinel_bad_json,
        sentinel_refusal,
        sentinel_corrupt,
    ];
    for s in sentinels {
        assert!(!err_bad.contains(s), "err_bad leaked {s}");
        assert!(!err_ref.contains(s), "err_ref leaked {s}");
    }

    let logs = capture.messages.lock().unwrap()[log_start..].join("\n");
    assert!(
        logs.contains("glow words: ledger file malformed"),
        "expected non-empty log capture denominator; got: {logs:?}"
    );
    for s in sentinels {
        assert!(!logs.contains(s), "log output leaked {s}");
    }

    let state_text = fs::read_to_string(state_path(root)).unwrap();
    for s in sentinels {
        assert!(!state_text.contains(s), "words-state.json leaked {s}");
    }

    // Recursively walk every file under `root`, excluding only the written test
    // input fixtures and the two private output files under `config/glow/words/`.
    let allowed_roots: BTreeSet<std::path::PathBuf> = [
        root.join("config/journal.json"),
        root.join("chronicle/20261207"),
        root.join("facets/personal/experiences/20261207.jsonl"),
        current_path(root),
        ledger_path(root),
        typed_path(root),
    ]
    .into_iter()
    .collect();

    fn walk_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk_files(&path, out);
            } else {
                out.push(path);
            }
        }
    }

    let mut all_files = Vec::new();
    walk_files(root, &mut all_files);
    let mut visited_non_fixture = 0usize;
    for file in all_files {
        if allowed_roots
            .iter()
            .any(|allowed| file == *allowed || file.starts_with(allowed))
        {
            continue;
        }
        visited_non_fixture += 1;
        let bytes = fs::read(&file).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        for s in sentinels {
            assert!(
                !text.contains(s),
                "unexpected file {} leaked sentinel {s}",
                file.display()
            );
        }
    }
    assert!(
        visited_non_fixture >= 2,
        "expected recursive walk to inspect state/receipt files (visited {visited_non_fixture})"
    );

    assert!(!root.join("talents").exists());
    assert!(!root.join("tokens").exists());
    assert!(!root.join("chronicle/20261207/health").exists());
}

#[test]
fn creative_moments_non_personal_social_included_and_meetings_excluded() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    write_facet(root, "studio", "Studio", false);

    write_activity(
        root,
        "studio",
        "20261208",
        json!({
            "id": "soc_1",
            "stream": "watch_audio",
            "activity": "social",
            "description": "Shared ceramic glaze sketches and kiln ideas with potters."
        }),
    );
    write_activity(
        root,
        "studio",
        "20261208",
        json!({
            "id": "mtg_1",
            "stream": "watch_audio",
            "activity": "meeting",
            "description": "Quarterly planning sync with operations."
        }),
    );
    write_activity(
        root,
        "studio",
        "20261208",
        json!({
            "id": "vid_1",
            "stream": "watch_audio",
            "activity": "social",
            "description": "Had a video call about recruiting schedules."
        }),
    );

    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    let ctx = gather_day_context(root, "20261208", &WordsLedger::default(), &catalog, &owner);
    assert!(ctx.has_today_content);
    assert!(
        ctx.today_text
            .contains("## Creative & Community Moments Today")
    );
    assert!(ctx.today_text.contains("ceramic glaze sketches"));
    assert!(!ctx.today_text.contains("Quarterly planning sync"));
    assert!(!ctx.today_text.contains("recruiting schedules"));
}

#[test]
fn place_catalog_keeps_display_names_separate_from_exclusions() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    let owner = OwnerContext::load(root);
    let read = || load_entity_catalog(root, &owner);
    let missing = read();
    assert!(!missing.unreadable && missing.hidden_or_work_places.is_empty());

    let path = solstone_core_location::places::store_path(root);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let write = |places: Value| {
        fs::write(&path, json!({"version": 1, "places": places}).to_string()).unwrap();
        read()
    };
    let catalog = write(json!([
        {"id":"a","latitude":1,"longitude":1,"name":" Cedar Mill, Hill ","alias":"work"},
        {"id":"b","latitude":2,"longitude":2,"name":"White Bay, Hill"},
        {"id":"c","latitude":3,"longitude":3,"name":"Sun Lake","dormant":true}
    ]));
    assert_eq!(
        catalog.hidden_or_work_places,
        BTreeSet::from(["cedar mill".into(), "cedar mill, hill".into()])
    );
    let names = catalog.entity_display_names;
    assert_eq!(names["white bay"], "White Bay");
    assert_eq!(names["white bay, hill"], "White Bay, Hill");
    assert!(!names.contains_key("cedar mill") && !names.contains_key("sun lake"));

    let catalog = write(json!([
        {"id":"d","latitude":4,"longitude":4,"alias":"work"},
        {"id":"e","latitude":5,"longitude":5,"alias":"home","hidden":true},
        {"id":"f","latitude":6,"longitude":6,"name":"Near Zürich, CH","hidden":true,"dormant":true}
    ]));
    assert_eq!(
        catalog.hidden_or_work_places,
        BTreeSet::from([
            "work".into(),
            "home".into(),
            "near zürich, ch".into(),
            "zürich".into()
        ])
    );
}

#[test]
fn unicode_location_cleaning_handles_case_length_changes() {
    assert_eq!(
        clean_location_label("Near İstanbul, Turkey"),
        Some("İstanbul".to_owned())
    );
    assert_eq!(clean_location_label("Near İİİİİİ"), None);
    assert_eq!(clean_location_label("Near one two three four, CA"), None);
    assert_eq!(
        clean_location_label("  山 川 海, JP "),
        Some("山 川 海".into())
    );
    let long = "山".repeat(33);
    assert_eq!(
        clean_location_label(&"山".repeat(32)),
        Some("山".repeat(32))
    );
    assert_eq!(clean_location_label(&long), None);
    for label in [format!("{long}, JP"), format!("nEaR {long}, JP")] {
        assert_eq!(clean_location_label(&label).as_ref(), Some(&long));
    }
    assert_eq!(
        clean_location_label("near Zürich, Switzerland"),
        Some("Zürich".to_owned())
    );
}

#[test]
fn corrupt_ledger_multi_day_recovers_on_later_non_quiet_day_and_quiet_does_not_spin() {
    // Multi-day catch-up: day 1 (20261204) is quiet (ops-only chronicle dir),
    // day 2 (20261205) has real content -> must skip quiet day 1 and recover on day 2.
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        fs::create_dir_all(words_dir(root)).unwrap();
        fs::write(ledger_path(root), b"{corrupt").unwrap();
        fs::write(current_path(root), br#"["preserved"]"#).unwrap();
        fs::create_dir_all(root.join("chronicle/20261204")).unwrap();
        write_experience(
            root,
            "personal",
            "20261205",
            json!({
                "id": "e_day2",
                "primary_facet": "personal",
                "anchor_day": "20261205",
                "started_at": "2026-12-05T10:00:00-07:00",
                "ended_at": "2026-12-05T11:00:00-07:00",
                "title": "Cedar tea",
                "summary": "Quiet cedar tea on the porch."
            }),
        );
        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let outcome = refresh_for_day_with_executor(
            root,
            "20261205",
            now,
            &|_: &GenerateRequest| {
                generated_ok(
                    json!({
                        "words": [{"word": "cedar tea", "importance": "medium", "kind": "moment"}],
                        "refine": [],
                        "drop": []
                    })
                    .to_string(),
                )
            },
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(
            outcome,
            RefreshOutcome::Tended {
                days: vec!["20261205".to_owned()],
                model_calls: 1
            }
        );
        let words: Vec<String> =
            serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
        assert_eq!(words, vec!["cedar tea"]);
    }

    // Quiet day with corrupt ledger defers once and stops spinning in plan_post_discovery_action.
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        fs::create_dir_all(words_dir(root)).unwrap();
        fs::write(ledger_path(root), b"{corrupt").unwrap();
        fs::write(current_path(root), br#"["preserved"]"#).unwrap();
        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let outcome = refresh_for_day_with_executor(
            root,
            "20261205",
            now,
            &|_: &GenerateRequest| panic!("quiet day must not invoke model"),
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(outcome, RefreshOutcome::QuietNoData);
        assert_eq!(
            plan_post_discovery_action(root, now, false),
            PostDiscoveryAction::None
        );
    }
}

#[test]
fn corrupt_state_with_valid_ledger_preserves_backoff_and_in_flight_blocks_duplicate() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    fs::create_dir_all(words_dir(root)).unwrap();
    let valid_ledger = WordsLedger {
        version: 1,
        last_tended_day: Some("20261204".to_owned()),
        entries: vec![LedgerEntry {
            word: "maya".to_owned(),
            kind: WordKind::Person,
            importance: 0.80,
            first_seen: "20261201".to_owned(),
            last_seen: "20261204".to_owned(),
            days_seen: 3,
            history: vec![],
            entity_id: None,
            display: None,
        }],
    };
    fs::write(
        ledger_path(root),
        serde_json::to_vec(&valid_ledger).unwrap(),
    )
    .unwrap();
    fs::write(current_path(root), br#"["maya"]"#).unwrap();
    fs::write(state_path(root), b"{corrupt-state").unwrap();

    write_experience(
        root,
        "personal",
        "20261205",
        json!({
            "id": "e_fail",
            "primary_facet": "personal",
            "anchor_day": "20261205",
            "started_at": "2026-12-05T10:00:00-07:00",
            "ended_at": "2026-12-05T11:00:00-07:00",
            "title": "Porch walk",
            "summary": "Walked under aspens."
        }),
    );

    let t0: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
    assert!(
        refresh_for_day_with_executor(
            root,
            "20261205",
            t0,
            &|_: &GenerateRequest| refused_response("provider unavailable"),
            &|| Ok(()),
        )
        .is_err()
    );

    // State MUST have retained last_tended_day == Some("20261204") from valid ledger,
    // so crash recovery does NOT fire and defeat the 15-minute backoff.
    let saved_state: WordsState =
        serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
    assert_eq!(saved_state.last_tended_day.as_deref(), Some("20261204"));
    assert!(saved_state.next_retry_after_ms.is_some());

    let t_soon = Timestamp::from_millisecond(t0.as_millisecond() + 60_000).unwrap();
    assert_eq!(
        plan_post_discovery_action(root, t_soon, false),
        PostDiscoveryAction::None
    );

    // Active cross-process in_flight_until_ms lease must also suppress duplicate dispatch.
    let leased = WordsState {
        version: 1,
        last_tended_day: Some("20261204".to_owned()),
        last_attempted_day: Some("20261204".to_owned()),
        last_outcome: Some("ok".to_owned()),
        in_flight_until_ms: Some(t0.as_millisecond() + 120_000),
        ..WordsState::default()
    };
    fs::write(state_path(root), serde_json::to_vec(&leased).unwrap()).unwrap();
    assert_eq!(
        plan_post_discovery_action(root, t_soon, false),
        PostDiscoveryAction::None
    );
    let t_expired = Timestamp::from_millisecond(t0.as_millisecond() + 130_000).unwrap();
    assert_eq!(
        plan_post_discovery_action(root, t_expired, false),
        PostDiscoveryAction::NeedsInference
    );
}

#[test]
fn person_disambiguation_survives_quiet_day_and_owner_first_name_collision() {
    let dir = init_journal("Daniel Park", json!({}));
    let root = dir.path();

    // Two full-name people already in the ledger without personal entity files
    // must NOT collapse to a single "alex" entry on a subsequent quiet day.
    let ledger = WordsLedger {
        version: 1,
        last_tended_day: Some("20261205".to_owned()),
        entries: vec![
            LedgerEntry {
                word: "alex rivera".to_owned(),
                kind: WordKind::Person,
                importance: 0.70,
                first_seen: "20261205".to_owned(),
                last_seen: "20261205".to_owned(),
                days_seen: 1,
                history: vec![],
                entity_id: None,
                display: None,
            },
            LedgerEntry {
                word: "alex chen".to_owned(),
                kind: WordKind::Person,
                importance: 0.68,
                first_seen: "20261205".to_owned(),
                last_seen: "20261205".to_owned(),
                days_seen: 1,
                history: vec![],
                entity_id: None,
                display: None,
            },
        ],
    };
    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    let (next, _) = apply_post_hook(
        &ledger,
        "20261206",
        None,
        &catalog,
        &owner,
        "# Today",
        &BTreeSet::new(),
    );
    let kept: BTreeSet<String> = next.entries.into_iter().map(|e| e.word).collect();
    assert!(kept.contains("alex rivera"));
    assert!(kept.contains("alex chen"));
    assert!(!kept.contains("alex"));

    // Friend sharing the owner's first name ("Daniel Kim" for owner "Daniel Park")
    // must keep full name with [ambiguous: use full name] in the prompt.
    write_activity(
        root,
        "personal",
        "20261206",
        json!({
            "id": "a_owner_first",
            "stream": "watch_audio",
            "activity": "social",
            "description": "Shared espresso with Daniel Kim at the park.",
            "participation": [{"name": "Daniel Kim", "role": "attendee"}]
        }),
    );
    let ctx = gather_day_context(root, "20261206", &WordsLedger::default(), &catalog, &owner);
    assert!(
        ctx.today_text
            .contains("- Daniel Kim (interacted) [ambiguous: use full name]"),
        "expected full name disambiguation for friend sharing owner first name, got:\n{}",
        ctx.today_text
    );
}

#[test]
fn speech_the_journal_cannot_place_is_left_out_in_either_wording() {
    let dir = init_journal("Daniel Park", json!({}));
    let root = dir.path();
    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    let openings = solstone_core_format::talent_display::someone_said_openings();
    for (index, opening) in openings.iter().enumerate() {
        write_activity(
            root,
            "personal",
            "20261206",
            json!({"id": format!("said_{index}"), "stream": "watch_audio", "activity": "social",
                "description": format!("{opening} \"The kiln is warm.\"")}),
        );
    }
    write_activity(
        root,
        "personal",
        "20261206",
        json!({"id": "kept", "stream": "watch_audio", "activity": "social",
            "description": "Glazed two bowls at the studio."}),
    );
    let ctx = gather_day_context(root, "20261206", &WordsLedger::default(), &catalog, &owner);
    assert!(ctx.today_text.contains("Glazed two bowls"));
    assert!(!ctx.today_text.contains("kiln"), "{}", ctx.today_text);
}

#[test]
fn detached_personal_entity_link_is_excluded_and_renamed_active_link_is_included() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();

    // 1. Detached/hidden personal link must NOT enter personal_circle or personal_desc,
    //    and a work-only person detached from personal stays blocked.
    write_entity(
        root,
        "hidden-colleague",
        json!({
            "id": "hidden-colleague",
            "name": "Pat Morgan",
            "type": "Person",
            "description": "Board member for quarterly reviews."
        }),
        None,
    );
    let detached_dir = root.join("facets/personal/entities/hidden-colleague");
    fs::create_dir_all(&detached_dir).unwrap();
    fs::write(
        detached_dir.join("entity.json"),
        json!({
            "entity_id": "hidden-colleague",
            "description": "detached-personal-secret",
            "detached": true,
            "detached_by": "hide"
        })
        .to_string(),
    )
    .unwrap();

    // 2. Active link whose relationship_dir != entity.id (renamed/merged) MUST join cleanly.
    write_entity(
        root,
        "claire-bennett",
        json!({
            "id": "claire-bennett",
            "name": "Claire Bennett",
            "type": "Person",
            "description": "Close neighbor."
        }),
        None,
    );
    let renamed_dir = root.join("facets/personal/entities/old-claire-slug");
    fs::create_dir_all(&renamed_dir).unwrap();
    fs::write(
        renamed_dir.join("entity.json"),
        json!({
            "entity_id": "claire-bennett",
            "description": "Neighbor who shares garden tomatoes."
        })
        .to_string(),
    )
    .unwrap();

    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);

    assert!(!catalog.personal_circle.contains("pat morgan"));
    assert!(!catalog.personal_circle.contains("pat"));
    assert!(catalog.blocked_entities.contains("pat morgan"));
    assert!(
        !catalog
            .person_descs
            .values()
            .any(|(_, desc)| desc.contains("detached-personal-secret"))
    );

    assert!(catalog.personal_circle.contains("claire bennett"));
    assert!(catalog.personal_circle.contains("claire"));
    let (_, claire_desc) = catalog
        .person_descs
        .get("claire bennett")
        .expect("renamed active link loaded");
    assert!(claire_desc.contains("garden tomatoes"));
}

#[test]
fn established_quiet_tick_retends_when_late_daily_completes_without_double_decay() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    fs::create_dir_all(words_dir(root)).unwrap();
    let seed = WordsLedger {
        version: 1,
        last_tended_day: Some("20261204".to_owned()),
        entries: vec![LedgerEntry {
            word: "maya".to_owned(),
            kind: WordKind::Person,
            importance: 0.88,
            first_seen: "20261201".to_owned(),
            last_seen: "20261204".to_owned(),
            days_seen: 4,
            history: vec![],
            entity_id: None,
            display: None,
        }],
    };
    fs::write(ledger_path(root), serde_json::to_vec(&seed).unwrap()).unwrap();
    fs::write(current_path(root), br#"["maya"]"#).unwrap();
    fs::write(
        state_path(root),
        serde_json::to_vec(&WordsState {
            version: 1,
            last_tended_day: Some("20261204".to_owned()),
            last_attempted_day: Some("20261204".to_owned()),
            last_outcome: Some("ok".to_owned()),
            ..WordsState::default()
        })
        .unwrap(),
    )
    .unwrap();

    // Midnight quiet tick runs before phone sync lands 20261205 segments.
    let now: Timestamp = "2026-12-06T08:00:00Z".parse().unwrap();
    let quiet = run_quiet_tick(root, now, false, &|| Ok(())).unwrap();
    assert_eq!(
        quiet,
        RefreshOutcome::Tended {
            days: vec!["20261205".to_owned()],
            model_calls: 0
        }
    );
    let after_quiet: WordsLedger =
        serde_json::from_slice(&fs::read(ledger_path(root)).unwrap()).unwrap();
    let maya_after_quiet = after_quiet.entries[0].importance;
    let maya_history_len = after_quiet.entries[0].history.len();

    // Later that morning, phone sync arrives and daily_lifecycle completes 20261205.
    write_experience(
        root,
        "personal",
        "20261205",
        json!({
            "id": "e_late",
            "primary_facet": "personal",
            "anchor_day": "20261205",
            "started_at": "2026-12-05T19:00:00-07:00",
            "ended_at": "2026-12-05T20:00:00-07:00",
            "title": "Late dinner",
            "summary": "Baked cedar sourdough loaf at home."
        }),
    );
    let later: Timestamp = "2026-12-06T15:00:00Z".parse().unwrap();
    let retended = refresh_after_daily_with_executor(
        root,
        "20261205",
        later,
        &|_: &GenerateRequest| {
            generated_ok(
                json!({
                    "words": [{"word": "sourdough", "importance": "medium", "kind": "moment"}],
                    "refine": [],
                    "drop": []
                })
                .to_string(),
            )
        },
        &|| Ok(()),
    )
    .unwrap();
    assert_eq!(
        retended,
        RefreshOutcome::Tended {
            days: vec!["20261205".to_owned()],
            model_calls: 1
        }
    );

    let final_ledger: WordsLedger =
        serde_json::from_slice(&fs::read(ledger_path(root)).unwrap()).unwrap();
    let maya = final_ledger
        .entries
        .iter()
        .find(|e| e.word == "maya")
        .expect("maya preserved");
    assert!((maya.importance - maya_after_quiet).abs() < 1e-6);
    assert_eq!(maya.history.len(), maya_history_len);
    assert!(final_ledger.entries.iter().any(|e| e.word == "sourdough"));
}

#[test]
fn refine_merge_preserves_min_first_seen_max_last_seen_max_importance_and_history() {
    let dir = init_journal("Samantha Lee", json!({}));
    let owner = OwnerContext::load(dir.path());
    let catalog = load_entity_catalog(dir.path(), &owner);

    let ledger = WordsLedger {
        version: 1,
        last_tended_day: Some("20261204".to_owned()),
        entries: vec![
            LedgerEntry {
                word: "chamomile".to_owned(),
                kind: WordKind::Moment,
                importance: 0.45,
                first_seen: "20261202".to_owned(),
                last_seen: "20261202".to_owned(),
                days_seen: 2,
                history: vec![HistoryEvent {
                    day: "20261202".to_owned(),
                    score: 0.45,
                    event: "added:low".to_owned(),
                }],
                entity_id: None,
                display: None,
            },
            LedgerEntry {
                word: "chamomille".to_owned(),
                kind: WordKind::Moment,
                importance: 0.72,
                first_seen: "20261201".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 4,
                history: vec![HistoryEvent {
                    day: "20261204".to_owned(),
                    score: 0.72,
                    event: "reinforced:medium".to_owned(),
                }],
                entity_id: None,
                display: None,
            },
        ],
    };

    let (merged, report) = apply_post_hook(
        &ledger,
        "20261205",
        Some(&ModelDelta {
            words: vec![],
            refine: vec![ModelRefineItem {
                from: "chamomille".to_owned(),
                to: "chamomile".to_owned(),
            }],
            drop: vec![],
        }),
        &catalog,
        &owner,
        "# Today",
        &BTreeSet::new(),
    );

    assert_eq!(report.refined, 1);
    assert_eq!(merged.entries.len(), 1);
    let entry = &merged.entries[0];
    assert_eq!(entry.word, "chamomile");
    assert_eq!(entry.first_seen, "20261201");
    assert_eq!(entry.last_seen, "20261204");
    assert_eq!(entry.days_seen, 4);
    assert!(entry.importance > 0.60);
    assert!(entry.history.iter().any(|h| h.event == "merged:chamomille"));
}

#[test]
fn wire_contract_256_cap_and_48_utf16_boundary() {
    let dir = init_journal("Samantha Lee", json!({}));
    let owner = OwnerContext::load(dir.path());
    let catalog = load_entity_catalog(dir.path(), &owner);

    // 48 UTF-16 code units: "a " (2) + 23 * "🌙" (46) = 48.
    let exact_48 = format!("a {}", "🌙".repeat(23));
    assert_eq!(exact_48.encode_utf16().count(), 48);
    // 49 UTF-16 code units: "a" (1) + 24 * "🌙" (48) = 49.
    let over_49 = format!("a{}", "🌙".repeat(24));
    assert_eq!(over_49.encode_utf16().count(), 49);

    let empty = BTreeSet::new();
    assert_eq!(
        normalize_word(
            &exact_48,
            WordKind::Moment,
            &catalog,
            &empty,
            &empty,
            &owner,
            &exact_48
        ),
        Some(exact_48.clone())
    );
    assert_eq!(
        normalize_word(
            &over_49,
            WordKind::Moment,
            &catalog,
            &empty,
            &empty,
            &owner,
            &over_49
        ),
        None
    );

    let mut delta_words = Vec::new();
    let mut today_lines = Vec::new();
    for i in 0..300 {
        let a = (b'a' + (i / 26) as u8) as char;
        let b = (b'a' + (i % 26) as u8) as char;
        let word = format!("meadow{a}{b}");
        today_lines.push(word.clone());
        delta_words.push(ModelWordItem {
            word,
            importance: if i == 0 {
                ImportanceTier::High
            } else {
                ImportanceTier::Medium
            },
            kind: WordKind::Moment,
        });
    }
    today_lines.push(exact_48.clone());
    delta_words.push(ModelWordItem {
        word: exact_48.clone(),
        importance: ImportanceTier::High,
        kind: WordKind::Moment,
    });
    let today_text = format!("# Today\n{}", today_lines.join("\n"));
    let (ledger, _) = apply_post_hook(
        &WordsLedger::default(),
        "20261208",
        Some(&ModelDelta {
            words: delta_words,
            refine: vec![ModelRefineItem {
                from: "nonexistent".to_owned(),
                to: "other".to_owned(),
            }],
            drop: vec![],
        }),
        &catalog,
        &owner,
        &today_text,
        &BTreeSet::new(),
    );

    let projected = project_current_words(&ledger);
    assert_eq!(projected.len(), MAX_WORDS);
    assert!(projected.contains(&exact_48));
    let mut seen = BTreeSet::new();
    for w in &projected {
        assert_eq!(w.trim(), w);
        assert!(!w.is_empty());
        assert!(!w.chars().any(char::is_control));
        assert!(w.encode_utf16().count() <= 48);
        assert_eq!(w.to_lowercase(), *w);
        assert!(seen.insert(w.clone()));
    }
}

#[test]
fn failed_quiet_retend_preserves_eligibility_backs_off_and_retries_to_publish() {
    // 1. Established ledger: midnight quiet tick, late daily retend fails with refusal,
    //    backoff blocks early retry, then post-backoff discovery & refresh succeeds without double-decay.
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        fs::create_dir_all(words_dir(root)).unwrap();
        let seed = WordsLedger {
            version: 1,
            last_tended_day: Some("20261204".to_owned()),
            entries: vec![LedgerEntry {
                word: "maya".to_owned(),
                kind: WordKind::Person,
                importance: 0.88,
                first_seen: "20261201".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 4,
                history: vec![],
                entity_id: None,
                display: None,
            }],
        };
        fs::write(ledger_path(root), serde_json::to_vec(&seed).unwrap()).unwrap();
        fs::write(current_path(root), br#"["maya"]"#).unwrap();
        fs::write(
            state_path(root),
            serde_json::to_vec(&WordsState {
                version: 1,
                last_tended_day: Some("20261204".to_owned()),
                last_attempted_day: Some("20261204".to_owned()),
                last_outcome: Some("ok".to_owned()),
                ..WordsState::default()
            })
            .unwrap(),
        )
        .unwrap();

        let t_midnight: Timestamp = "2026-12-06T08:00:00Z".parse().unwrap();
        let quiet = run_quiet_tick(root, t_midnight, false, &|| Ok(())).unwrap();
        assert_eq!(
            quiet,
            RefreshOutcome::Tended {
                days: vec!["20261205".to_owned()],
                model_calls: 0
            }
        );
        let maya_after_quiet =
            serde_json::from_slice::<WordsLedger>(&fs::read(ledger_path(root)).unwrap())
                .unwrap()
                .entries[0]
                .importance;

        // Late sync lands an experience for 20261205, then refresh_after_daily fails transiently.
        write_experience(
            root,
            "personal",
            "20261205",
            json!({
                "id": "e_late_retry",
                "primary_facet": "personal",
                "anchor_day": "20261205",
                "started_at": "2026-12-05T19:00:00-07:00",
                "ended_at": "2026-12-05T20:00:00-07:00",
                "title": "Late dinner",
                "summary": "Baked cedar sourdough loaf at home."
            }),
        );
        let t_fail: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        assert!(
            refresh_after_daily_with_executor(
                root,
                "20261205",
                t_fail,
                &|_: &GenerateRequest| refused_response("transient timeout"),
                &|| Ok(()),
            )
            .is_err()
        );
        let failed_state: WordsState =
            serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
        assert_eq!(failed_state.last_tended_day.as_deref(), Some("20261205"));
        assert_eq!(failed_state.pending_retend_day.as_deref(), Some("20261205"));
        assert!(failed_state.next_retry_after_ms.is_some());

        // During backoff, discovery stays quiet.
        let t_soon = Timestamp::from_millisecond(t_fail.as_millisecond() + 60_000).unwrap();
        assert_eq!(
            plan_post_discovery_action(root, t_soon, false),
            PostDiscoveryAction::None
        );

        // Once backoff elapses, discovery sees NeedsInference and retry publishes cleanly.
        let t_retry =
            Timestamp::from_millisecond(t_fail.as_millisecond() + FAILURE_BACKOFF_MS + 1_000)
                .unwrap();
        assert_eq!(
            plan_post_discovery_action(root, t_retry, false),
            PostDiscoveryAction::NeedsInference
        );
        let retried = refresh_for_day_with_executor(
            root,
            "20261205",
            t_retry,
            &|_: &GenerateRequest| {
                generated_ok(
                    json!({
                        "words": [{"word": "sourdough", "importance": "medium", "kind": "moment"}],
                        "refine": [],
                        "drop": []
                    })
                    .to_string(),
                )
            },
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(
            retried,
            RefreshOutcome::Tended {
                days: vec!["20261205".to_owned()],
                model_calls: 1
            }
        );

        let final_state: WordsState =
            serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
        assert_eq!(final_state.pending_retend_day, None);
        assert_eq!(final_state.last_outcome.as_deref(), Some("ok"));

        let final_ledger: WordsLedger =
            serde_json::from_slice(&fs::read(ledger_path(root)).unwrap()).unwrap();
        let maya = final_ledger
            .entries
            .iter()
            .find(|e| e.word == "maya")
            .expect("maya preserved");
        assert!((maya.importance - maya_after_quiet).abs() < 1e-6);
        assert!(final_ledger.entries.iter().any(|e| e.word == "sourdough"));
    }

    // 2. Empty-ledger quiet_empty retend also survives transient failure and publishes after backoff.
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        let t_midnight: Timestamp = "2026-12-06T08:00:00Z".parse().unwrap();
        assert_eq!(
            run_quiet_tick(root, t_midnight, false, &|| Ok(())).unwrap(),
            RefreshOutcome::QuietNoData
        );
        write_experience(
            root,
            "personal",
            "20261205",
            json!({
                "id": "e_first_late",
                "primary_facet": "personal",
                "anchor_day": "20261205",
                "started_at": "2026-12-05T19:00:00-07:00",
                "ended_at": "2026-12-05T20:00:00-07:00",
                "title": "Porch tea",
                "summary": "Shared chamomile tea under cedar pines."
            }),
        );
        let t_fail: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        assert!(
            refresh_after_daily_with_executor(
                root,
                "20261205",
                t_fail,
                &|_: &GenerateRequest| refused_response("provider unavailable"),
                &|| Ok(()),
            )
            .is_err()
        );
        let t_retry =
            Timestamp::from_millisecond(t_fail.as_millisecond() + FAILURE_BACKOFF_MS + 1_000)
                .unwrap();
        assert_eq!(
            plan_post_discovery_action(root, t_retry, false),
            PostDiscoveryAction::NeedsInference
        );
        let retried = refresh_for_day_with_executor(
            root,
            "20261205",
            t_retry,
            &|_: &GenerateRequest| {
                generated_ok(
                    json!({
                        "words": [{"word": "chamomile tea", "importance": "medium", "kind": "moment"}],
                        "refine": [],
                        "drop": []
                    })
                    .to_string(),
                )
            },
            &|| Ok(()),
        )
        .unwrap();
        assert_eq!(
            retried,
            RefreshOutcome::Tended {
                days: vec!["20261205".to_owned()],
                model_calls: 1
            }
        );
        let words: Vec<String> =
            serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
        assert_eq!(words, vec!["chamomile tea"]);
    }
}

#[test]
fn empty_and_wrong_key_model_json_rejected_as_invalid_output() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    fs::create_dir_all(words_dir(root)).unwrap();
    let seed = WordsLedger {
        version: 1,
        last_tended_day: Some("20261204".to_owned()),
        entries: vec![LedgerEntry {
            word: "maya".to_owned(),
            kind: WordKind::Person,
            importance: 0.85,
            first_seen: "20261201".to_owned(),
            last_seen: "20261204".to_owned(),
            days_seen: 3,
            history: vec![],
            entity_id: None,
            display: None,
        }],
    };
    let saved_ledger = serde_json::to_vec(&seed).unwrap();
    let saved_current = br#"["maya"]"#.to_vec();
    fs::write(ledger_path(root), &saved_ledger).unwrap();
    fs::write(current_path(root), &saved_current).unwrap();
    fs::write(
        state_path(root),
        serde_json::to_vec(&WordsState {
            version: 1,
            last_tended_day: Some("20261204".to_owned()),
            last_attempted_day: Some("20261204".to_owned()),
            last_outcome: Some("ok".to_owned()),
            ..WordsState::default()
        })
        .unwrap(),
    )
    .unwrap();
    write_experience(
        root,
        "personal",
        "20261205",
        json!({
            "id": "e_schema",
            "primary_facet": "personal",
            "anchor_day": "20261205",
            "started_at": "2026-12-05T10:00:00-07:00",
            "ended_at": "2026-12-05T11:00:00-07:00",
            "title": "Morning garden",
            "summary": "Watered basil and cedar herbs."
        }),
    );

    let t0: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
    for (idx, bad_payload) in ["{}", r#"{"items":[]}"#, r#"{"words":[]}"#]
        .iter()
        .enumerate()
    {
        let now = Timestamp::from_millisecond(
            t0.as_millisecond() + (idx as i64) * (FAILURE_BACKOFF_MS + 1_000),
        )
        .unwrap();
        let payload = (*bad_payload).to_owned();
        let err = refresh_for_day_with_executor(
            root,
            "20261205",
            now,
            &move |_: &GenerateRequest| generated_ok(payload.clone()),
            &|| Ok(()),
        )
        .unwrap_err();
        assert_eq!(err, "glow words: invalid model output");
        let state: WordsState =
            serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
        assert_eq!(state.last_outcome.as_deref(), Some(OUTCOME_INVALID_OUTPUT));
        assert_eq!(state.last_tended_day.as_deref(), Some("20261204"));
        assert!(state.next_retry_after_ms.is_some());
        assert_eq!(fs::read(ledger_path(root)).unwrap(), saved_ledger);
        assert_eq!(fs::read(current_path(root)).unwrap(), saved_current);
    }
}

#[test]
fn clear_in_flight_locked_respects_lease_ownership() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    fs::create_dir_all(state_path(root).parent().unwrap()).unwrap();

    let winner_lease = 2_000_000_000_000i64;
    let loser_lease = 1_999_999_000_000i64;
    fs::write(
        state_path(root),
        serde_json::to_vec(&WordsState {
            version: 1,
            last_tended_day: Some("20261204".to_owned()),
            in_flight_until_ms: Some(winner_lease),
            ..WordsState::default()
        })
        .unwrap(),
    )
    .unwrap();

    // Stale runner attempting to clear its older lease must NOT clobber the winner's lease.
    clear_in_flight_locked(root, Some(loser_lease), &|| Ok(())).unwrap();
    let after_stale: WordsState =
        serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
    assert_eq!(after_stale.in_flight_until_ms, Some(winner_lease));

    // Owner clearing its own lease succeeds.
    clear_in_flight_locked(root, Some(winner_lease), &|| Ok(())).unwrap();
    let after_owner: WordsState =
        serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
    assert_eq!(after_owner.in_flight_until_ms, None);
}

#[test]
fn default_stream_activities_linked_by_experiences_are_indexed_filtered_and_deduped() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    let day = "20261209";

    // Create default-stream chronicle segments directly under chronicle/<day>/<key>
    // so effective_activity_stream resolves "_default".
    fs::create_dir_all(root.join("chronicle").join(day).join("090000_60")).unwrap();
    fs::create_dir_all(root.join("chronicle").join(day).join("140000_60")).unwrap();

    // 1. Default-stream ops activity (omits "stream") linked by Experience with stream "_default".
    let ops_act = json!({
        "id": "act_default_ops",
        "activity": "coding",
        "segments": ["090000_60"],
        "description": "Debugged compiler workspace issues."
    });
    assert_eq!(
        solstone_core_segment::effective_activity_stream(root, day, ops_act.as_object().unwrap()),
        Some("_default")
    );
    write_activity(root, "personal", day, ops_act);
    write_experience(
        root,
        "personal",
        day,
        json!({
            "id": "exp_default_ops",
            "primary_facet": "personal",
            "anchor_day": day,
            "started_at": "2026-12-09T09:00:00-07:00",
            "ended_at": "2026-12-09T10:00:00-07:00",
            "title": "Hidden ops chapter",
            "summary": "Spent the morning focused quietly at the desk.",
            "activities": [{"day": day, "stream": "_default", "id": "act_default_ops"}]
        }),
    );

    // 2. Default-stream warm activity (omits "stream") linked by legacy Experience with empty stream "".
    write_activity(
        root,
        "personal",
        day,
        json!({
            "id": "act_default_warm",
            "activity": "social",
            "segments": ["140000_60"],
            "description": "unique-default-activity-line talking about wildflowers."
        }),
    );
    write_experience(
        root,
        "personal",
        day,
        json!({
            "id": "exp_default_warm",
            "primary_facet": "personal",
            "anchor_day": day,
            "started_at": "2026-12-09T14:00:00-07:00",
            "ended_at": "2026-12-09T15:00:00-07:00",
            "title": "Wildflower porch afternoon",
            "summary": "Relaxed on the porch sketching meadow wildflowers.",
            "activities": [{"day": day, "stream": "", "id": "act_default_warm"}]
        }),
    );

    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    let ctx = gather_day_context(root, day, &WordsLedger::default(), &catalog, &owner);

    assert!(ctx.has_today_content);
    // Ops Experience linked via "_default" MUST be filtered out because linked act is coding.
    assert!(!ctx.today_text.contains("Hidden ops chapter"));
    // Warm Experience is kept, and its covered default-stream activity MUST NOT duplicate into personal_live.
    assert!(ctx.today_text.contains("Wildflower porch afternoon"));
    assert!(!ctx.today_text.contains("unique-default-activity-line"));
}

#[test]
fn checkpoint_cancellation_mid_inference_performs_zero_disk_writes() {
    // 0. Already-cancelled checkpoint before start creates nothing under config/glow/.
    {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let err = refresh_for_day_with_executor(
            root,
            "20261205",
            now,
            &|_: &GenerateRequest| panic!("must not execute when pre-cancelled"),
            &|| Err("restore fence active".to_owned()),
        )
        .unwrap_err();
        assert_eq!(err, "glow words: cancelled");
        assert!(!root.join("config/glow").exists());
    }

    // 1. Mid-inference cancellation on Generated, Refused, and ClientError performs ZERO
    //    writes to words-state.json, ledger.json, or current.json after checkpoint flips.
    for mode in ["generated", "refused", "client_err"] {
        let dir = init_journal("Samantha Lee", json!({}));
        let root = dir.path();
        fs::create_dir_all(words_dir(root)).unwrap();
        let seed = WordsLedger {
            version: 1,
            last_tended_day: Some("20261204".to_owned()),
            entries: vec![LedgerEntry {
                word: "maya".to_owned(),
                kind: WordKind::Person,
                importance: 0.85,
                first_seen: "20261201".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 3,
                history: vec![],
                entity_id: None,
                display: None,
            }],
        };
        let saved_ledger = serde_json::to_vec(&seed).unwrap();
        let saved_current = br#"["maya"]"#.to_vec();
        fs::write(ledger_path(root), &saved_ledger).unwrap();
        fs::write(current_path(root), &saved_current).unwrap();
        fs::write(
            state_path(root),
            serde_json::to_vec(&WordsState {
                version: 1,
                last_tended_day: Some("20261204".to_owned()),
                last_attempted_day: Some("20261204".to_owned()),
                last_outcome: Some("ok".to_owned()),
                ..WordsState::default()
            })
            .unwrap(),
        )
        .unwrap();
        write_experience(
            root,
            "personal",
            "20261205",
            json!({
                "id": "e_cancel",
                "primary_facet": "personal",
                "anchor_day": "20261205",
                "started_at": "2026-12-05T10:00:00-07:00",
                "ended_at": "2026-12-05T11:00:00-07:00",
                "title": "Porch tea",
                "summary": "Shared chamomile tea with Maya."
            }),
        );

        let cancelled = Arc::new(AtomicBool::new(false));
        let cancelled_exec = Arc::clone(&cancelled);
        let state_at_cancel: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
        let state_capture = Arc::clone(&state_at_cancel);
        let state_file = state_path(root);

        let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
        let err = refresh_for_day_with_executor(
            root,
            "20261205",
            now,
            &move |_: &GenerateRequest| {
                // Capture words-state.json (with its Phase-A lease) at the moment cancellation fires.
                *state_capture.lock().unwrap() = fs::read(&state_file).unwrap();
                cancelled_exec.store(true, Ordering::Release);
                match mode {
                    "generated" => generated_ok(
                        json!({
                            "words": [{"word": "chamomile tea", "importance": "medium", "kind": "moment"}],
                            "refine": [],
                            "drop": []
                        })
                        .to_string(),
                    ),
                    "refused" => refused_response("provider timeout"),
                    _ => Err(ClientError::Resolve("executor transport error".to_owned())),
                }
            },
            &|| {
                if cancelled.load(Ordering::Acquire) {
                    Err("restore fence active".to_owned())
                } else {
                    Ok(())
                }
            },
        )
        .unwrap_err();

        assert_eq!(err, "glow words: cancelled", "mode={mode}");
        assert_eq!(
            fs::read(state_path(root)).unwrap(),
            *state_at_cancel.lock().unwrap(),
            "words-state.json was mutated after checkpoint flipped in mode={mode}"
        );
        assert_eq!(fs::read(ledger_path(root)).unwrap(), saved_ledger);
        assert_eq!(fs::read(current_path(root)).unwrap(), saved_current);
    }
}

#[test]
fn apply_post_hook_blocks_ungrounded_echo_and_reinforces_grounded_prior_entry() {
    let dir = init_journal("Samantha Lee", json!({}));
    let owner = OwnerContext::load(dir.path());
    let catalog = load_entity_catalog(dir.path(), &owner);

    let seed = WordsLedger {
        version: 1,
        last_tended_day: Some("20261204".to_owned()),
        entries: vec![
            LedgerEntry {
                word: "maya".to_owned(),
                kind: WordKind::Person,
                importance: 0.80,
                first_seen: "20261201".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 3,
                history: vec![HistoryEvent {
                    day: "20261204".to_owned(),
                    score: 0.80,
                    event: "reinforced:high".to_owned(),
                }],
                entity_id: None,
                display: None,
            },
            LedgerEntry {
                word: "boulder".to_owned(),
                kind: WordKind::Place,
                importance: 0.60,
                first_seen: "20261202".to_owned(),
                last_seen: "20261204".to_owned(),
                days_seen: 2,
                history: vec![HistoryEvent {
                    day: "20261204".to_owned(),
                    score: 0.60,
                    event: "reinforced:medium".to_owned(),
                }],
                entity_id: None,
                display: None,
            },
        ],
    };

    // Today's text mentions ONLY Maya (not Boulder).
    let today_text = "# Today's Journal Evidence (2026-12-05)\n\n## Today's Lived Experiences\n- Walked with Maya along the creek.";
    let (next, report) = apply_post_hook(
        &seed,
        "20261205",
        Some(&ModelDelta {
            words: vec![
                ModelWordItem {
                    word: "maya".to_owned(),
                    importance: ImportanceTier::Medium,
                    kind: WordKind::Person,
                },
                ModelWordItem {
                    word: "boulder".to_owned(),
                    importance: ImportanceTier::High,
                    kind: WordKind::Place,
                },
            ],
            refine: vec![],
            drop: vec![],
        }),
        &catalog,
        &owner,
        today_text,
        &BTreeSet::new(),
    );

    assert_eq!(report.echo_blocked, 1);
    assert_eq!(report.reinforced, 1);

    let maya = next
        .entries
        .iter()
        .find(|e| e.word == "maya")
        .expect("maya kept");
    assert_eq!(maya.days_seen, 4);
    assert_eq!(maya.last_seen, "20261205");
    // Independent math: half_life(3) = 4 + 24*(1 - exp(-0.5)) ~= 13.44326d;
    // decayed = round4(0.80 * 0.5^(1 / 13.44326)) = 0.7598;
    // reinforced = round4(max(0.7598 + 0.35 * 0.62 * (1 - 0.7598), 0.62)) = 0.8119.
    assert!(
        (maya.importance - 0.8119_f64).abs() < 1e-4,
        "expected ~0.8119, got {}",
        maya.importance
    );
    let maya_last = maya.history.last().unwrap();
    assert_eq!(maya_last.event, "reinforced:medium");
    assert!((maya_last.score - 0.812_f64).abs() < 1e-3);

    let boulder = next
        .entries
        .iter()
        .find(|e| e.word == "boulder")
        .expect("boulder kept decayed");
    assert_eq!(boulder.days_seen, 2);
    assert_eq!(boulder.last_seen, "20261204");
    // Independent math: half_life(2) = 4 + 24*(1 - exp(-0.25)) ~= 9.30878d;
    // decayed = round4(0.60 * 0.5^(1 / 9.30878)) = 0.5569.
    assert!(
        (boulder.importance - 0.5569_f64).abs() < 1e-4,
        "expected ~0.5569, got {}",
        boulder.importance
    );
    assert_eq!(boulder.history.last().unwrap().event, "decayed");
}

#[test]
fn racing_quiet_writer_cannot_clobber_published_quiet_day() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    fs::create_dir_all(words_dir(root)).unwrap();
    let published = WordsLedger {
        version: 1,
        last_tended_day: Some("20261205".to_owned()),
        entries: vec![LedgerEntry {
            word: "maya".to_owned(),
            kind: WordKind::Person,
            importance: 0.82,
            first_seen: "20261201".to_owned(),
            last_seen: "20261205".to_owned(),
            days_seen: 4,
            history: vec![],
            entity_id: None,
            display: None,
        }],
    };
    let published_bytes = serde_json::to_vec(&published).unwrap();
    fs::write(ledger_path(root), &published_bytes).unwrap();
    fs::write(current_path(root), br#"["maya"]"#).unwrap();
    fs::write(
        state_path(root),
        serde_json::to_vec(&WordsState {
            version: 1,
            last_tended_day: Some("20261205".to_owned()),
            last_attempted_day: Some("20261205".to_owned()),
            last_outcome: Some(OUTCOME_QUIET.to_owned()),
            ..WordsState::default()
        })
        .unwrap(),
    )
    .unwrap();

    // A stale quiet-empty or stale quiet runner without pending_retend_day MUST NOT overwrite.
    assert!(!record_quiet_empty_locked(root, "20261205", None, &|| Ok(())).unwrap());
    assert!(
        !publish_day_locked(
            root,
            "20261205",
            &WordsLedger::default(),
            OUTCOME_QUIET,
            None,
            &|| Ok(()),
        )
        .unwrap()
    );
    assert_eq!(fs::read(ledger_path(root)).unwrap(), published_bytes);
    let state: WordsState = serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
    assert_eq!(state.last_outcome.as_deref(), Some(OUTCOME_QUIET));
}

#[test]
fn crash_recovery_recovers_prior_projection_without_decaying_pending_daily_yesterday() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    fs::create_dir_all(words_dir(root)).unwrap();

    // Crash after writing ledger for yesterday - 1 (20261204) while state still says 20261203.
    // Near-floor word (0.125) would be pruned if yesterday (20261205) were prematurely decayed!
    let ledger = WordsLedger {
        version: 1,
        last_tended_day: Some("20261204".to_owned()),
        entries: vec![LedgerEntry {
            word: "pinecone".to_owned(),
            kind: WordKind::Moment,
            importance: 0.125,
            first_seen: "20261204".to_owned(),
            last_seen: "20261204".to_owned(),
            days_seen: 1,
            history: vec![],
            entity_id: None,
            display: None,
        }],
    };
    let saved_ledger = serde_json::to_vec(&ledger).unwrap();
    fs::write(ledger_path(root), &saved_ledger).unwrap();
    fs::write(current_path(root), br#"["stale"]"#).unwrap();
    fs::write(
        state_path(root),
        serde_json::to_vec(&WordsState {
            version: 1,
            last_tended_day: Some("20261203".to_owned()),
            last_attempted_day: Some("20261203".to_owned()),
            last_outcome: Some(OUTCOME_OK.to_owned()),
            ..WordsState::default()
        })
        .unwrap(),
    )
    .unwrap();

    // Today is 2026-12-06 (yesterday = 20261205), and 20261205 still awaits daily_lifecycle.
    let now: Timestamp = "2026-12-06T12:00:00Z".parse().unwrap();
    assert_eq!(
        plan_post_discovery_action(root, now, true),
        PostDiscoveryAction::QuietTick
    );

    let outcome = run_quiet_tick(root, now, true, &|| Ok(())).unwrap();
    assert_eq!(
        outcome,
        RefreshOutcome::RecoveredProjection {
            day: "20261204".to_owned()
        }
    );

    // Projection for 20261204 was recovered, ledger was NOT decayed or pruned for 20261205.
    let current: Vec<String> =
        serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
    assert_eq!(current, vec!["pinecone"]);
    assert_eq!(fs::read(ledger_path(root)).unwrap(), saved_ledger);
    let state: WordsState = serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
    assert_eq!(state.last_tended_day.as_deref(), Some("20261204"));

    // Subsequent pass while daily is still pending stays quiet (None).
    assert_eq!(
        plan_post_discovery_action(root, now, true),
        PostDiscoveryAction::None
    );
}

#[test]
fn stale_runner_failure_and_corrupt_deferral_do_not_clobber_published_day_or_newer_lease() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    fs::create_dir_all(state_path(root).parent().unwrap()).unwrap();

    // 1. Winning runner already published day as ok; stale runner failing must leave state untouched.
    let published_state = WordsState {
        version: 1,
        last_tended_day: Some("20261205".to_owned()),
        last_attempted_day: Some("20261205".to_owned()),
        last_outcome: Some(OUTCOME_OK.to_owned()),
        consecutive_failures: 0,
        next_retry_after_ms: None,
        in_flight_until_ms: None,
        pending_retend_day: None,
    };
    fs::write(
        state_path(root),
        serde_json::to_vec(&published_state).unwrap(),
    )
    .unwrap();
    let stale_lease = Some(1_999_999_000_000i64);
    record_failure_backoff_locked(
        root,
        "20261205",
        2_000_000_000_000,
        OUTCOME_REFUSED,
        stale_lease,
        &|| Ok(()),
    )
    .unwrap();
    record_corrupt_ledger_deferred_locked(root, "20261205", stale_lease, &|| Ok(())).unwrap();
    let after_pub: WordsState =
        serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
    assert_eq!(after_pub, published_state);

    // 2. Newer runner took over the lease; stale runner failing must not clobber newer lease.
    let newer_lease_state = WordsState {
        version: 1,
        last_tended_day: Some("20261204".to_owned()),
        last_attempted_day: Some("20261204".to_owned()),
        last_outcome: Some(OUTCOME_OK.to_owned()),
        consecutive_failures: 0,
        next_retry_after_ms: None,
        in_flight_until_ms: Some(2_000_500_000_000),
        pending_retend_day: None,
    };
    fs::write(
        state_path(root),
        serde_json::to_vec(&newer_lease_state).unwrap(),
    )
    .unwrap();
    record_failure_backoff_locked(
        root,
        "20261205",
        2_000_000_000_000,
        OUTCOME_REFUSED,
        stale_lease,
        &|| Ok(()),
    )
    .unwrap();
    record_corrupt_ledger_deferred_locked(root, "20261205", stale_lease, &|| Ok(())).unwrap();
    let after_lease: WordsState =
        serde_json::from_slice(&fs::read(state_path(root)).unwrap()).unwrap();
    assert_eq!(after_lease, newer_lease_state);
}

#[test]
fn fallback_location_places_leave_out_a_device_that_stayed_at_home() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    let header = r#"{"accuracy":"full","fix_count":0,"gap":false,"kind":"location","platform":"ios","schema":"solstone.location.segment/1","source":"location","tier":"full"}"#;
    let photo = header
        .replace("ios", "photo")
        .replace(r#""source":"location""#, r#""source":"photo_exif""#);
    let visit = |segment: &str, from: &str, to: &str, at: (f64, f64)| {
        let dir = root.join("chronicle").join(segment);
        fs::create_dir_all(&dir).unwrap();
        let header = if segment.contains("photos") {
            &photo
        } else {
            header
        };
        let line = json!({"arrival": from, "departure": to, "h_acc": 20, "lat": at.0,
            "lon": at.1, "schema": "solstone.location.visit/1"});
        fs::write(
            dir.join(solstone_core_location::day::LOCATION_FILE),
            format!("{header}\n{line}\n"),
        )
        .unwrap();
    };
    // A tablet in Denver from December 8 to 12. On the 10th a phone was in
    // Golden, and a photo was taken in Boulder.
    visit(
        "20261212/tablet_location/110000_300",
        "2026-12-08T17:00:00Z",
        "2026-12-12T18:00:00Z",
        (39.7527, -105.0001),
    );
    visit(
        "20261210/phone_location/110000_300",
        "2026-12-10T17:00:00Z",
        "2026-12-10T18:00:00Z",
        (39.7555, -105.2211),
    );
    visit(
        "20261210/photos/130000_1",
        "2026-12-10T20:00:00Z",
        "2026-12-10T20:00:00Z",
        (40.0150, -105.2705),
    );
    fs::create_dir_all(root.join("chronicle/20261211/laptop/090000_300")).unwrap();
    let mut passes = solstone_core_location::Reconciler::default();
    solstone_core_location::reconcile_journal(root, &mut passes).unwrap();
    let on = |day: &str| gather_fallback_location_places(root, day, &BTreeSet::new());
    let (out, home) = (on("20261210"), on("20261211"));
    assert_eq!(
        (out, home),
        (
            vec!["Golden".to_owned(), "Boulder".to_owned()],
            vec!["Denver".to_owned()]
        )
    );
}

#[test]
fn fallback_location_places_honors_owner_names_hidden_places_work_alias_and_damaged_store() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    let day = "20261210";

    let header = r#"{"accuracy":"full","fix_count":0,"gap":false,"kind":"location","platform":"ios","schema":"solstone.location.segment/1","source":"location","tier":"full"}"#;
    let write_loc = |seg: &str, body: &str| {
        let seg_dir = root
            .join("chronicle")
            .join(day)
            .join("phone_mobile-segment")
            .join(seg);
        fs::create_dir_all(&seg_dir).unwrap();
        fs::write(
            seg_dir.join(solstone_core_location::day::LOCATION_FILE),
            format!("{header}\n{body}\n"),
        )
        .unwrap();
    };

    // 1. Visible owner-named Visit ("Cedar Studio") at (39.7527, -105.0001).
    write_loc(
        "100000_300",
        r#"{"arrival":"2026-12-10T17:00:00Z","departure":"2026-12-10T17:45:00Z","h_acc":20,"lat":39.7527,"lon":-105.0001,"schema":"solstone.location.visit/1"}"#,
    );
    // 2. Work-aliased Visit ("Corp Office") at (39.7400, -104.9900) — must be excluded.
    write_loc(
        "110000_300",
        r#"{"arrival":"2026-12-10T18:00:00Z","departure":"2026-12-10T18:45:00Z","h_acc":20,"lat":39.7400,"lon":-104.9900,"schema":"solstone.location.visit/1"}"#,
    );
    // 3. Hidden Visit at (40.0150, -105.2705) (Boulder) — must be excluded.
    write_loc(
        "120000_300",
        r#"{"arrival":"2026-12-10T19:00:00Z","departure":"2026-12-10T19:45:00Z","h_acc":20,"lat":40.0150,"lon":-105.2705,"schema":"solstone.location.visit/1"}"#,
    );
    // 4. Partially-hidden Readings (one fix inside hidden Boulder radius, one outside in Boulder) — Reach::Part must be excluded!
    write_loc(
        "130000_300",
        concat!(
            r#"{"alt":null,"course":null,"h_acc":10.0,"lat":40.0150,"lon":-105.2705,"schema":"solstone.location.fix/1","speed":null,"stationary":false,"t":"2026-12-10T20:00:10Z","v_acc":null}"#,
            "\n",
            r#"{"alt":null,"course":null,"h_acc":10.0,"lat":40.0170,"lon":-105.2705,"schema":"solstone.location.fix/1","speed":null,"stationary":false,"t":"2026-12-10T20:03:10Z","v_acc":null}"#
        ),
    );
    // 5. Clear Readings in Golden (39.7555, -105.2211) — Reach::Clear must be included!
    write_loc(
        "140000_300",
        concat!(
            r#"{"alt":null,"course":null,"h_acc":10.0,"lat":39.7555,"lon":-105.2211,"schema":"solstone.location.fix/1","speed":null,"stationary":false,"t":"2026-12-10T21:00:10Z","v_acc":null}"#,
            "\n",
            r#"{"alt":null,"course":null,"h_acc":10.0,"lat":39.7556,"lon":-105.2212,"schema":"solstone.location.fix/1","speed":null,"stationary":false,"t":"2026-12-10T21:04:10Z","v_acc":null}"#
        ),
    );

    let places_file = solstone_core_location::places::store_path(root);
    fs::create_dir_all(places_file.parent().unwrap()).unwrap();
    let store = solstone_core_location::places::PlaceStore {
        version: 1,
        places: vec![
            solstone_core_location::places::Place {
                id: "p_cedar".to_owned(),
                latitude: 39.7527,
                longitude: -105.0001,
                name: Some("Cedar Studio".to_owned()),
                alias: None,
                hidden: false,
                days: vec![day.to_owned()],
                dormant: false,
            },
            solstone_core_location::places::Place {
                id: "p_work".to_owned(),
                latitude: 39.7400,
                longitude: -104.9900,
                name: Some("Corp Office".to_owned()),
                alias: Some(solstone_core_location::places::Alias::Work),
                hidden: false,
                days: vec![day.to_owned()],
                dormant: false,
            },
            solstone_core_location::places::Place {
                id: "p_hidden".to_owned(),
                latitude: 40.0150,
                longitude: -105.2705,
                name: Some("Private Clinic".to_owned()),
                alias: None,
                hidden: true,
                days: vec![day.to_owned()],
                dormant: false,
            },
        ],
    };
    fs::write(&places_file, serde_json::to_vec(&store).unwrap()).unwrap();

    let places = gather_fallback_location_places(root, day, &BTreeSet::new());
    assert!(
        places.iter().any(|p| p == "Cedar Studio"),
        "expected visible owner-named Cedar Studio, got {places:?}"
    );
    assert!(
        places.iter().any(|p| p == "Golden"),
        "expected Reach::Clear Readings town Golden, got {places:?}"
    );
    assert!(
        !places.iter().any(|p| p.eq_ignore_ascii_case("Corp Office")),
        "Work-aliased place must be excluded, got {places:?}"
    );
    assert!(
        !places
            .iter()
            .any(|p| p.eq_ignore_ascii_case("Private Clinic") || p.eq_ignore_ascii_case("Boulder")),
        "hidden Visit and Reach::Part Readings must be excluded, got {places:?}"
    );

    // Damaged places.json MUST fail closed and emit zero fallback places.
    fs::write(&places_file, b"{damaged-places-json").unwrap();
    let failed_closed = gather_fallback_location_places(root, day, &BTreeSet::new());
    assert!(
        failed_closed.is_empty(),
        "damaged places.json must fail closed, got {failed_closed:?}"
    );
}

#[test]
fn a_persons_id_that_reads_like_a_hidden_name_doesnt_hide_them() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    let friend = Some("Close friend.");
    let person = |id: &str, name: &str| json!({"id": id, "name": name, "type": "Person"});
    write_entity(root, "hung", person("hung", "Hưng"), friend);
    write_entity(
        root,
        "harbor",
        json!({"id": "harbor", "name": "Harbor House", "type": "Project"}),
        friend,
    );
    let hidden =
        ["Hung", "harbor"].map(|name| json!({"name": name, "hidden_at": "2026-12-09T07:00:00Z"}));
    fs::write(
        root.join("facets/personal/hidden-names.json"),
        json!({ "names": hidden }).to_string(),
    )
    .unwrap();
    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    let bound = |word: &str| {
        catalog
            .unique_person_entities
            .get(word)
            .map(|to| to.0.as_str())
    };
    assert_eq!(bound("hưng"), Some("hung"));
    // Only a person's id is no name.
    assert!(catalog.blocked_entities.contains("harbor house"));

    // Hung, saved, is someone else than Hùng, who is hidden.
    fs::remove_file(root.join("facets/personal/hidden-names.json")).unwrap();
    let mut hidden = person("hung", "Hùng");
    hidden["blocked"] = json!(true);
    write_entity(root, "hung", hidden, friend);
    write_entity(root, "hung_2", person("hung_2", "Hung"), friend);
    let catalog = load_entity_catalog(root, &owner);
    let bound = |word: &str| {
        catalog
            .unique_person_entities
            .get(word)
            .map(|to| to.0.as_str())
    };
    assert_eq!((bound("hung"), bound("hùng")), (Some("hung_2"), None));
}

#[test]
fn hidden_names_json_blocks_a_non_work_person() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    let day = "20261210";

    // Ordinary non-work friend with a detached_by:"hide" link (no work-only keywords!).
    write_entity(
        root,
        "taylor-brooks",
        json!({
            "id": "taylor-brooks",
            "name": "Taylor Brooks",
            "type": "Person",
            "description": "Old neighbor from summer hiking club."
        }),
        None,
    );
    let hidden_link_dir = root.join("facets/personal/entities/taylor-brooks");
    fs::create_dir_all(&hidden_link_dir).unwrap();
    fs::write(
        hidden_link_dir.join("entity.json"),
        json!({
            "entity_id": "taylor-brooks",
            "detached": true,
            "detached_by": "hide"
        })
        .to_string(),
    )
    .unwrap();

    // Ordinary non-work detected names with NO entity records, hidden via hidden-names.json
    // (including a single-word name "Kieran" to verify subtoken blocking on multi-word phrases).
    fs::write(
        root.join("facets/personal/hidden-names.json"),
        json!({
            "names": [
                {"name": "Jordan Reed", "hidden_at": "2026-12-09T07:00:00Z"},
                {"name": "Kieran", "hidden_at": "2026-12-09T07:05:00Z"}
            ]
        })
        .to_string(),
    )
    .unwrap();

    // Unhidden friend.
    write_entity(
        root,
        "maya-lin",
        json!({
            "id": "maya-lin",
            "name": "Maya Lin",
            "type": "Person",
            "description": "Close friend."
        }),
        Some("Close friend."),
    );

    write_activity(
        root,
        "personal",
        day,
        json!({
            "id": "act_hidden_test",
            "stream": "watch_audio",
            "activity": "social",
            "description": "Saw Jordan Reed, Taylor Brooks, and Maya Lin at the park.",
            "participation": [
                {"name": "Jordan Reed", "role": "attendee"},
                {"name": "Taylor Brooks", "role": "attendee"},
                {"name": "Maya Lin", "role": "attendee"}
            ]
        }),
    );

    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    assert!(!catalog.unreadable);
    let ctx = gather_day_context(root, day, &WordsLedger::default(), &catalog, &owner);
    assert!(ctx.today_text.contains("## People in Today's Interactions"));
    assert!(ctx.today_text.contains("- Maya (interacted):"));
    assert!(!ctx.today_text.contains("- Jordan"));
    assert!(!ctx.today_text.contains("- Taylor"));

    // normalize_word must also reject hidden names even if echoed by model.
    let empty = BTreeSet::new();
    let lower = ctx.today_text.to_lowercase();
    assert_eq!(
        normalize_word(
            "Jordan Reed",
            WordKind::Person,
            &catalog,
            &empty,
            &empty,
            &owner,
            &lower
        ),
        None
    );
    assert_eq!(
        normalize_word(
            "Taylor Brooks",
            WordKind::Person,
            &catalog,
            &empty,
            &empty,
            &owner,
            &lower
        ),
        None
    );
    assert_eq!(
        normalize_word(
            "kieran coffee",
            WordKind::Moment,
            &catalog,
            &empty,
            &empty,
            &owner,
            "kieran coffee"
        ),
        None
    );
    assert_eq!(
        normalize_word(
            "Maya Lin",
            WordKind::Person,
            &catalog,
            &empty,
            &empty,
            &owner,
            &lower
        ),
        Some("maya".to_owned())
    );
}

#[test]
fn blocked_two_word_persons_are_rejected_before_first_name_collapse_even_when_grounded() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();

    // 1. Globally owner-blocked 2-word Person (no facet link at all).
    write_entity(
        root,
        "victor-crane",
        json!({
            "id": "victor-crane",
            "name": "Victor Crane",
            "type": "Person",
            "blocked": true,
            "description": "Former acquaintance."
        }),
        None,
    );
    // 2. Work-only 2-word Person (no personal link).
    write_entity(
        root,
        "morgan-patel",
        json!({
            "id": "morgan-patel",
            "name": "Morgan Patel",
            "type": "Person",
            "description": "Institutional investor at a startup accelerator."
        }),
        None,
    );
    // 3. Media/fictional 2-word Person.
    write_entity(
        root,
        "commander-sisko",
        json!({
            "id": "commander-sisko",
            "name": "Commander Sisko",
            "type": "Person",
            "description": "Fictional television character."
        }),
        None,
    );

    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    let empty = BTreeSet::new();

    // Ground ALL THREE full names verbatim in today's Experience text so grounding cannot mask a bypass.
    let today_text = "# Today's Journal Evidence (2026-12-10)\n\n## Today's Lived Experiences\n- Walked past Victor Crane and Morgan Patel while discussing Commander Sisko and cedar tea.";
    let lower = today_text.to_lowercase();

    for blocked_name in ["Victor Crane", "Morgan Patel", "Commander Sisko"] {
        assert_eq!(
            normalize_word(
                blocked_name,
                WordKind::Person,
                &catalog,
                &empty,
                &empty,
                &owner,
                &lower
            ),
            None,
            "{blocked_name} must be rejected before 2-word first-name collapse"
        );
    }

    let (ledger, report) = apply_post_hook(
        &WordsLedger::default(),
        "20261210",
        Some(&ModelDelta {
            words: vec![
                ModelWordItem {
                    word: "Victor Crane".to_owned(),
                    importance: ImportanceTier::High,
                    kind: WordKind::Person,
                },
                ModelWordItem {
                    word: "Morgan Patel".to_owned(),
                    importance: ImportanceTier::High,
                    kind: WordKind::Person,
                },
                ModelWordItem {
                    word: "Commander Sisko".to_owned(),
                    importance: ImportanceTier::High,
                    kind: WordKind::Person,
                },
                ModelWordItem {
                    word: "cedar tea".to_owned(),
                    importance: ImportanceTier::Medium,
                    kind: WordKind::Moment,
                },
            ],
            refine: vec![],
            drop: vec![],
        }),
        &catalog,
        &owner,
        today_text,
        &empty,
    );
    assert_eq!(report.rejected_raw, 3);
    let words = project_current_words(&ledger);
    assert_eq!(words, vec!["cedar tea"]);
}

#[test]
fn typed_glow_words_project_kind_display_entity_binding_and_persistence() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();

    // Unique personal person -> binds entity_id and first-name display "Maya".
    write_entity(
        root,
        "maya-lin",
        json!({
            "id": "maya-lin",
            "name": "Maya Lin",
            "type": "Person",
            "description": "Close friend and potter."
        }),
        Some("personal"),
    );
    // Sole work-only person -> must NEVER bind entity_id even if "Alex" is mentioned.
    write_entity(
        root,
        "alex-rivera",
        json!({
            "id": "alex-rivera",
            "name": "Alex Rivera",
            "type": "Person",
            "description": "Institutional investor at a venture capital firm."
        }),
        None,
    );
    // Collision across personal + work-only -> "jordan" must NOT bind entity_id.
    write_entity(
        root,
        "jordan-park",
        json!({
            "id": "jordan-park",
            "name": "Jordan Park",
            "type": "Person",
            "description": "Childhood friend."
        }),
        Some("personal"),
    );
    write_entity(
        root,
        "jordan-vance",
        json!({
            "id": "jordan-vance",
            "name": "Jordan Vance",
            "type": "Person",
            "description": "Professional acquaintance from recruiting."
        }),
        None,
    );
    // Eligible personal Project vs blocked/stopword projects.
    write_entity(
        root,
        "cedar-boat",
        json!({
            "id": "cedar-boat",
            "name": "Cedar Boat",
            "type": "Project",
            "description": "Hand-built wooden canoe in the garage."
        }),
        Some("personal"),
    );
    write_entity(
        root,
        "notes-proj",
        json!({
            "id": "notes-proj",
            "name": "Notes",
            "type": "Project",
            "description": "Generic stopword project name."
        }),
        Some("personal"),
    );
    write_entity(
        root,
        "blocked-proj",
        json!({
            "id": "blocked-proj",
            "name": "Hidden Craft",
            "type": "Project",
            "blocked": true
        }),
        Some("personal"),
    );

    write_experience(
        root,
        "personal",
        "20261210",
        json!({
            "id": "exp_20261210_1",
            "primary_facet": "personal",
            "anchor_day": "20261210",
            "started_at": "2026-12-10T14:00:00-07:00",
            "ended_at": "2026-12-10T16:00:00-07:00",
            "title": "Afternoon with Maya, Alex, and Jordan",
            "summary": "Worked on Cedar Boat in Santa Fe with Maya and Jordan, met Alex, had Morning Coffee and Deep Sleep, walked past Istanbul and Straße. Also saw MAYA shouting and Notes and Hidden Craft.",
            "locations": ["Santa Fe"],
            "entities": ["maya-lin", "jordan-park", "cedar-boat", "notes-proj", "blocked-proj"]
        }),
    );

    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    let ctx = gather_day_context(root, "20261210", &WordsLedger::default(), &catalog, &owner);
    assert!(
        ctx.full_context.contains("## Projects Alive Today")
            && ctx.full_context.contains("- Cedar Boat"),
        "personal Project entity must appear in Projects Alive Today: {}",
        ctx.full_context
    );
    assert!(
        !ctx.full_context.contains("- Notes") && !ctx.full_context.contains("- Hidden Craft"),
        "stopword and blocked projects must be excluded from Projects Alive Today"
    );

    let exec = |_: &GenerateRequest| {
        generated_ok(
            json!({
                "words": [
                    {"word": "maya", "importance": "high", "kind": "person"},
                    {"word": "jordan", "importance": "medium", "kind": "person"},
                    {"word": "cedar boat", "importance": "high", "kind": "project"},
                    {"word": "santa fe", "importance": "high", "kind": "place"},
                    {"word": "morning coffee", "importance": "low", "kind": "moment"},
                    {"word": "deep sleep", "importance": "medium", "kind": "health"},
                    {"word": "straße", "importance": "low", "kind": "place"}
                ],
                "refine": [],
                "drop": []
            })
            .to_string(),
        )
    };
    let outcome = refresh_for_day_with_executor(
        root,
        "20261210",
        "2026-12-11T08:00:00Z".parse::<Timestamp>().unwrap(),
        &exec,
        &|| Ok(()),
    )
    .unwrap();
    assert!(matches!(outcome, RefreshOutcome::Tended { .. }));

    let typed: TypedWordsProjection =
        serde_json::from_slice(&fs::read(typed_path(root)).unwrap()).unwrap();
    assert_eq!(typed.v, 1);

    let by_word: std::collections::BTreeMap<_, _> =
        typed.entries.iter().map(|e| (e.word.as_str(), e)).collect();
    // Unique personal person -> bound entity_id and first-name display "Maya" (not "Maya Lin" or "MAYA").
    assert_eq!(by_word["maya"].display, "Maya");
    assert_eq!(by_word["maya"].entity_id.as_deref(), Some("maya-lin"));
    assert_eq!(by_word["maya"].kind.wire_kind(), WireWordKind::Person);

    // Colliding first name (personal + work-only) -> entity_id MUST stay None.
    assert_eq!(by_word["jordan"].display, "Jordan");
    assert_eq!(by_word["jordan"].entity_id, None);

    // Personal project -> kind Project, proper display, no entity_id.
    assert_eq!(by_word["cedar boat"].kind, WordKind::Project);
    assert_eq!(
        by_word["cedar boat"].kind.wire_kind(),
        WireWordKind::Project
    );
    assert_eq!(by_word["cedar boat"].display, "Cedar Boat");
    assert_eq!(by_word["cedar boat"].entity_id, None);

    // Place -> proper casing from surface text; Unicode sharp-s does not panic.
    assert_eq!(by_word["santa fe"].display, "Santa Fe");
    assert_eq!(by_word["straße"].display, "Straße");

    // Moment & Health -> stay lowercase even when capitalized in today_text, and collapse to Thing on wire.
    assert_eq!(by_word["morning coffee"].display, "morning coffee");
    assert_eq!(
        by_word["morning coffee"].kind.wire_kind(),
        WireWordKind::Thing
    );
    assert_eq!(by_word["deep sleep"].display, "deep sleep");
    assert_eq!(by_word["deep sleep"].kind.wire_kind(), WireWordKind::Thing);

    // Verify sole work-only person never binds entity_id even if forced in apply_post_hook.
    let (ledger_alex, _) = apply_post_hook(
        &WordsLedger::default(),
        "20261210",
        Some(&ModelDelta {
            words: vec![ModelWordItem {
                word: "alex".to_owned(),
                importance: ImportanceTier::Medium,
                kind: WordKind::Person,
            }],
            refine: vec![],
            drop: vec![],
        }),
        &catalog,
        &owner,
        "Met Alex for coffee.",
        &BTreeSet::new(),
    );
    assert!(
        ledger_alex
            .entries
            .iter()
            .all(|e| e.entity_id.as_deref() != Some("alex-rivera")),
        "work-only person must never bind entity_id"
    );

    // Verify refine re-derives display cleanly rather than preserving stale pre-refine text,
    // and ALL-CAPS spans like "MAYA" never become shouting display.
    let seed = WordsLedger {
        version: 1,
        last_tended_day: Some("20261210".to_owned()),
        entries: vec![LedgerEntry {
            word: "sante fe".to_owned(),
            kind: WordKind::Place,
            importance: 0.7,
            first_seen: "20261210".to_owned(),
            last_seen: "20261210".to_owned(),
            days_seen: 2,
            history: vec![],
            entity_id: None,
            display: Some("Sante Fe".to_owned()),
        }],
    };
    let (refined, _) = apply_post_hook(
        &seed,
        "20261211",
        Some(&ModelDelta {
            words: vec![],
            refine: vec![ModelRefineItem {
                from: "sante fe".to_owned(),
                to: "santa fe".to_owned(),
            }],
            drop: vec![],
        }),
        &catalog,
        &owner,
        "Drove through Santa Fe and İSTANBUL before sunset.",
        &BTreeSet::new(),
    );
    assert_eq!(refined.entries[0].word, "santa fe");
    assert_eq!(refined.entries[0].display.as_deref(), Some("Santa Fe"));

    // All-caps-only surface text must not produce shouting display.
    let (caps, _) = apply_post_hook(
        &WordsLedger::default(),
        "20261211",
        Some(&ModelDelta {
            words: vec![ModelWordItem {
                word: "taos".to_owned(),
                importance: ImportanceTier::Medium,
                kind: WordKind::Place,
            }],
            refine: vec![],
            drop: vec![],
        }),
        &catalog,
        &owner,
        "Visited TAOS at sunrise.",
        &BTreeSet::new(),
    );
    assert_eq!(caps.entries[0].display, None);

    // Legacy ledger.json without entity_id/display deserializes cleanly.
    let legacy_json = json!({
        "version": 1,
        "last_tended_day": "20261209",
        "entries": [{
            "word": "maya",
            "kind": "person",
            "importance": 0.8,
            "first_seen": "20261201",
            "last_seen": "20261209",
            "days_seen": 3
        }]
    });
    let parsed: WordsLedger = serde_json::from_value(legacy_json).unwrap();
    assert_eq!(parsed.entries[0].entity_id, None);
    assert_eq!(parsed.entries[0].display, None);

    // Lowercase mention before capitalized mention in the same day must not lock display to
    // lowercase, and a legacy lowercase display upgrades once capitalized evidence appears.
    let lowercase_seed = WordsLedger {
        version: 1,
        last_tended_day: Some("20261210".to_owned()),
        entries: vec![LedgerEntry {
            word: "taos".to_owned(),
            kind: WordKind::Place,
            importance: 0.7,
            first_seen: "20261210".to_owned(),
            last_seen: "20261210".to_owned(),
            days_seen: 2,
            history: vec![],
            entity_id: None,
            display: Some("taos".to_owned()),
        }],
    };
    let (upgraded, _) = apply_post_hook(
        &lowercase_seed,
        "20261211",
        Some(&ModelDelta {
            words: vec![
                ModelWordItem {
                    word: "taos".to_owned(),
                    importance: ImportanceTier::Medium,
                    kind: WordKind::Place,
                },
                ModelWordItem {
                    word: "mesa".to_owned(),
                    importance: ImportanceTier::Medium,
                    kind: WordKind::Place,
                },
            ],
            refine: vec![],
            drop: vec![],
        }),
        &catalog,
        &owner,
        "drove to taos then Taos, walked past mesa and Mesa at dusk.",
        &BTreeSet::new(),
    );
    let up_map: std::collections::BTreeMap<_, _> = upgraded
        .entries
        .iter()
        .map(|e| (e.word.as_str(), e.display.as_deref()))
        .collect();
    assert_eq!(up_map["taos"], Some("Taos"));
    assert_eq!(up_map["mesa"], Some("Mesa"));

    // Mismatched folder vs written entity id with a nameless detached_by: "hide" link must
    // still hide the entity from unique_person_entities and personal_projects.
    write_entity(
        root,
        "mismatched-elena-dir",
        json!({
            "id": "written-elena-id",
            "name": "Elena Park",
            "type": "Person",
            "description": "Close friend."
        }),
        None,
    );
    let hide_link_dir = root.join("facets/personal/entities/written-elena-id");
    fs::create_dir_all(&hide_link_dir).unwrap();
    fs::write(
        hide_link_dir.join("entity.json"),
        json!({
            "entity_id": "written-elena-id",
            "detached": true,
            "detached_by": "hide"
        })
        .to_string(),
    )
    .unwrap();
    let catalog_with_hidden = load_entity_catalog(root, &owner);
    assert!(
        !catalog_with_hidden
            .unique_person_entities
            .contains_key("elena")
            && !catalog_with_hidden
                .unique_person_entities
                .contains_key("elena park"),
        "mismatched folder/id entity hidden via nameless detached_by:hide must be excluded"
    );
    assert!(catalog_with_hidden.blocked_entities.contains("elena park"));
}

#[test]
fn a_hidden_place_is_let_go_and_a_damaged_entity_is_logged_without_its_name() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();

    // Seed ledger with Person, Project, Place, and Moment entries.
    let seed = WordsLedger {
        version: 1,
        last_tended_day: Some("20261209".to_owned()),
        entries: vec![
            LedgerEntry {
                word: "maya".to_owned(),
                kind: WordKind::Person,
                importance: 0.9,
                first_seen: "20261201".to_owned(),
                last_seen: "20261209".to_owned(),
                days_seen: 6,
                history: vec![],
                entity_id: Some("maya-lin".to_owned()),
                display: Some("Maya".to_owned()),
            },
            LedgerEntry {
                word: "cedar boat".to_owned(),
                kind: WordKind::Project,
                importance: 0.85,
                first_seen: "20261201".to_owned(),
                last_seen: "20261209".to_owned(),
                days_seen: 6,
                history: vec![],
                entity_id: None,
                display: Some("Cedar Boat".to_owned()),
            },
            LedgerEntry {
                word: "santa fe".to_owned(),
                kind: WordKind::Place,
                importance: 0.8,
                first_seen: "20261201".to_owned(),
                last_seen: "20261209".to_owned(),
                days_seen: 6,
                history: vec![],
                entity_id: None,
                display: Some("Santa Fe".to_owned()),
            },
            LedgerEntry {
                word: "downtown office".to_owned(),
                kind: WordKind::Place,
                importance: 0.75,
                first_seen: "20261201".to_owned(),
                last_seen: "20261209".to_owned(),
                days_seen: 4,
                history: vec![],
                entity_id: None,
                display: Some("Downtown Office".to_owned()),
            },
            LedgerEntry {
                word: "cedar tea".to_owned(),
                kind: WordKind::Moment,
                importance: 0.7,
                first_seen: "20261201".to_owned(),
                last_seen: "20261209".to_owned(),
                days_seen: 4,
                history: vec![],
                entity_id: None,
                display: None,
            },
        ],
    };
    fs::create_dir_all(words_dir(root)).unwrap();
    fs::write(ledger_path(root), serde_json::to_vec(&seed).unwrap()).unwrap();
    fs::create_dir_all(root.join("solstone/apps/map")).unwrap();
    // Hiding "Downtown Office, Suite 400" (clean_location_label -> "downtown office")
    // sweeps it on the next quiet day and keeps "santa fe".
    fs::write(
        root.join("solstone/apps/map/places.json"),
        serde_json::to_vec(&json!({
            "version": 1,
            "places": [{
                "id": "p1",
                "latitude": 35.68,
                "longitude": -105.93,
                "name": "Downtown Office, Suite 400",
                "alias": "work",
                "hidden": true
            }]
        }))
        .unwrap(),
    )
    .unwrap();
    let exec_unused = |_: &GenerateRequest| generated_ok("{}".to_owned());
    refresh_for_day_with_executor(
        root,
        "20261210",
        "2026-12-11T08:00:00Z".parse::<Timestamp>().unwrap(),
        &exec_unused,
        &|| Ok(()),
    )
    .unwrap();
    let ledger_after_valid_places: WordsLedger =
        serde_json::from_slice(&fs::read(ledger_path(root)).unwrap()).unwrap();
    assert!(
        ledger_after_valid_places
            .entries
            .iter()
            .any(|e| e.word == "santa fe")
    );
    assert!(
        !ledger_after_valid_places
            .entries
            .iter()
            .any(|e| e.word == "downtown office"),
        "hidden/work place must be swept via clean_location_label match"
    );

    // A malformed entity.json is reported without its slug.
    let bad_dir = root.join("entities/bad_slug_sentinel");
    fs::create_dir_all(&bad_dir).unwrap();
    fs::write(bad_dir.join("entity.json"), b"{ corrupt").unwrap();
    let cap = log_capture();
    let log_start = cap.messages.lock().unwrap().len();
    log::warn!("control_log_denominator_malformed_test");
    refresh_for_day_with_executor(
        root,
        "20261211",
        "2026-12-12T08:00:00Z".parse::<Timestamp>().unwrap(),
        &exec_unused,
        &|| Ok(()),
    )
    .unwrap();
    let logs = {
        let guard = cap.messages.lock().unwrap();
        let start = log_start.min(guard.len());
        guard[start..].join("\n")
    };
    assert!(logs.contains("control_log_denominator_malformed_test"));
    assert!(
        !logs.contains("bad_slug_sentinel"),
        "malformed entity slug must never be logged: {logs}"
    );
}

#[test]
fn a_theme_never_takes_a_persons_casing_or_entity() {
    let dir = init_journal("Samantha Lee", json!({}));
    let owner = OwnerContext::load(dir.path());
    // Cross-kind ledger merge & projection: a Theme colliding with a Person must never inherit
    // Person casing (`display`) or `entity_id`.
    let colliding = WordsLedger {
        version: 1,
        last_tended_day: Some("20261211".to_owned()),
        entries: vec![
            LedgerEntry {
                word: "robin".to_owned(),
                kind: WordKind::Theme,
                importance: 0.7,
                first_seen: "20261201".to_owned(),
                last_seen: "20261211".to_owned(),
                days_seen: 3,
                history: vec![],
                entity_id: None,
                display: Some("Robin".to_owned()),
            },
            LedgerEntry {
                word: "Robin".to_owned(),
                kind: WordKind::Person,
                importance: 0.6,
                first_seen: "20261202".to_owned(),
                last_seen: "20261211".to_owned(),
                days_seen: 2,
                history: vec![],
                entity_id: Some("robin-entity".to_owned()),
                display: Some("Robin".to_owned()),
            },
        ],
    };
    let projected = project_typed_words(&colliding);
    let robin_proj = projected
        .entries
        .iter()
        .find(|e| e.word == "robin")
        .unwrap();
    assert_eq!(robin_proj.kind, WordKind::Theme);
    assert_eq!(robin_proj.display, "robin");
    assert!(robin_proj.entity_id.is_none());

    let mut person_catalog = EntityCatalog::default();
    person_catalog.unique_person_entities.insert(
        "robin".to_owned(),
        ("robin-entity".to_owned(), "Robin".to_owned()),
    );
    let (merged, _) = apply_post_hook(
        &colliding,
        "20261212",
        None,
        &person_catalog,
        &owner,
        "Saw a robin in the yard.",
        &BTreeSet::new(),
    );
    let robin_merged = merged.entries.iter().find(|e| e.word == "robin").unwrap();
    assert_eq!(robin_merged.kind, WordKind::Theme);
    assert!(robin_merged.display.is_none());
    assert!(robin_merged.entity_id.is_none());
}

/// The Glow files of a journal, by name.
fn glow_files(root: &Path) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    let mut folders = vec![root.join("config/glow")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    files
}

fn write_places(root: &Path, places: Value) {
    fs::create_dir_all(root.join("solstone/apps/map")).unwrap();
    fs::write(
        root.join("solstone/apps/map/places.json"),
        json!({"version": 1, "places": places}).to_string(),
    )
    .unwrap();
}

fn picked(word: &str, kind: WordKind) -> ModelWordItem {
    ModelWordItem {
        word: word.to_owned(),
        importance: ImportanceTier::High,
        kind,
    }
}

fn learned(word: &str, kind: WordKind, entity_id: Option<&str>) -> LedgerEntry {
    LedgerEntry {
        word: word.to_owned(),
        kind,
        importance: 0.9,
        first_seen: "20261201".to_owned(),
        last_seen: "20261209".to_owned(),
        days_seen: 5,
        history: vec![],
        entity_id: entity_id.map(str::to_owned),
        display: None,
    }
}

#[test]
fn a_private_name_is_no_word_of_any_kind() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    write_entity(
        root,
        "bob-smith",
        json!({"id": "bob-smith", "name": "Bob Smith", "type": "Person", "blocked": true}),
        None,
    );
    write_places(
        root,
        json!([
            {"id": "p1", "latitude": 35.68, "longitude": -105.93, "name": "Orchard", "hidden": true},
            {"id": "p2", "latitude": 35.78, "longitude": -105.83, "alias": "work"}
        ]),
    );
    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    let today = "Bob dinner, an orchard picnic, samantha smiling, yard work and a harbor walk.";
    let kinds = [
        WordKind::Theme,
        WordKind::Moment,
        WordKind::Health,
        WordKind::Project,
    ];
    for kind in kinds {
        let (ledger, _) = apply_post_hook(
            &WordsLedger::default(),
            "20261210",
            Some(&ModelDelta {
                words: ["bob", "bob dinner", "orchard", "orchard picnic", "samantha"]
                    .map(|word| picked(word, kind))
                    .to_vec(),
                refine: vec![],
                drop: vec![],
            }),
            &catalog,
            &owner,
            today,
            &BTreeSet::new(),
        );
        assert_eq!(project_current_words(&ledger), [""; 0], "{kind:?}");
    }

    // One learned before is let go, and a refined one isn't kept either.
    let (ledger, _) = apply_post_hook(
        &WordsLedger {
            version: 1,
            last_tended_day: Some("20261209".to_owned()),
            entries: vec![
                learned("bob dinner", WordKind::Theme, None),
                learned("orchard", WordKind::Moment, None),
                learned("quiet picnic", WordKind::Moment, None),
            ],
        },
        "20261210",
        Some(&ModelDelta {
            words: vec![
                picked("yard work", WordKind::Theme),
                picked("harbor walk", WordKind::Moment),
            ],
            refine: vec![ModelRefineItem {
                from: "quiet picnic".to_owned(),
                to: "orchard picnic".to_owned(),
            }],
            drop: vec![],
        }),
        &catalog,
        &owner,
        today,
        &BTreeSet::new(),
    );
    let words: BTreeSet<String> = project_current_words(&ledger).into_iter().collect();
    let kept = ["harbor walk", "quiet picnic", "yard work"].map(str::to_owned);
    assert_eq!(words, BTreeSet::from(kept));
}

#[test]
fn someone_shown_isnt_called_by_a_first_name_a_blocked_person_has() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    let friend = Some("Close friend.");
    write_entity(
        root,
        "bob-lee",
        json!({"id": "bob-lee", "name": "Bob Lee", "type": "Person"}),
        friend,
    );
    let tend = |ledger: &WordsLedger| {
        let owner = OwnerContext::load(root);
        let catalog = load_entity_catalog(root, &owner);
        let delta = ModelDelta {
            words: vec![picked("Bob Lee", WordKind::Person)],
            refine: vec![],
            drop: vec![],
        };
        let (ledger, _) = apply_post_hook(
            ledger,
            "20261210",
            Some(&delta),
            &catalog,
            &owner,
            "Tea with Bob Lee.",
            &BTreeSet::new(),
        );
        project_current_words(&ledger)
    };
    assert_eq!(tend(&WordsLedger::default()), ["bob"]);

    for (blocked, hidden_by) in [(true, "owner"), (false, "hide")] {
        write_entity(
            root,
            "bob-smith",
            json!({"id": "bob-smith", "name": "Bob Smith", "type": "Person", "blocked": blocked}),
            None,
        );
        let link = root.join("facets/personal/entities/bob-smith");
        fs::create_dir_all(&link).unwrap();
        fs::write(
            link.join("entity.json"),
            json!({"entity_id": "bob-smith", "detached": true, "detached_by": hidden_by})
                .to_string(),
        )
        .unwrap();
        assert_eq!(tend(&WordsLedger::default()), ["bob lee"], "{blocked}");

        // One already known to be of someone who is shown stays theirs.
        let owner = OwnerContext::load(root);
        let catalog = load_entity_catalog(root, &owner);
        for (whose, kept) in [
            (Some("bob-lee"), true),
            (Some("bob-smith"), false),
            (None, false),
        ] {
            let ledger = WordsLedger {
                version: 1,
                last_tended_day: Some("20261209".to_owned()),
                entries: vec![learned("bob", WordKind::Person, whose)],
            };
            let none = BTreeSet::new();
            let (ledger, _) =
                apply_post_hook(&ledger, "20261210", None, &catalog, &owner, "", &none);
            let days_seen: Vec<u32> = ledger.entries.iter().map(|e| e.days_seen).collect();
            assert_eq!(days_seen == [5], kept, "{blocked} {whose:?}");
        }
    }
}

#[test]
fn nothing_is_tended_while_what_is_private_cant_be_read() {
    let day = |day: &str, iso: &str| {
        json!({
            "id": format!("exp_{day}"),
            "primary_facet": "personal",
            "anchor_day": day,
            "started_at": format!("{iso}T10:00:00-07:00"),
            "ended_at": format!("{iso}T11:00:00-07:00"),
            "title": "Harbor walk",
            "summary": "A harbor walk with cedar tea."
        })
    };
    let days = [
        ("20261207", "2026-12-07"),
        ("20261208", "2026-12-08"),
        ("20261209", "2026-12-09"),
        ("20261210", "2026-12-10"),
    ];
    let now: Timestamp = "2026-12-11T15:00:00Z".parse().unwrap();
    for damaged in [
        "facets/personal/hidden-names.json",
        "facets/friends/facet.json",
        "entities/someone/entity.json",
        "solstone/apps/map/places.json",
        "config/journal.json",
    ] {
        for recovering in [false, true] {
            let case = format!("{damaged}, recovering: {recovering}");
            let dir = init_journal("Samantha Lee", json!({}));
            let root = dir.path();
            for (key, iso) in days {
                write_experience(root, "personal", key, day(key, iso));
            }
            fs::create_dir_all(words_dir(root)).unwrap();
            let ledger = WordsLedger {
                version: 1,
                last_tended_day: Some("20261206".to_owned()),
                entries: vec![learned("cedar tea", WordKind::Moment, None)],
            };
            fs::write(ledger_path(root), serde_json::to_vec(&ledger).unwrap()).unwrap();
            fs::write(current_path(root), br#"["cedar tea"]"#).unwrap();
            let state = WordsState {
                version: 1,
                last_tended_day: Some(if recovering { "20261205" } else { "20261206" }.to_owned()),
                ..WordsState::default()
            };
            fs::write(state_path(root), serde_json::to_vec(&state).unwrap()).unwrap();
            assert_ne!(
                plan_post_discovery_action(root, now, false),
                PostDiscoveryAction::None,
                "{case}"
            );

            let path = root.join(damaged);
            let before = fs::read(&path).ok();
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"{ damaged").unwrap();
            let files = glow_files(root);
            for _ in 0..2 {
                assert_eq!(
                    plan_post_discovery_action(root, now, false),
                    PostDiscoveryAction::None,
                    "{case}"
                );
                let no_model = |_: &GenerateRequest| panic!("a model was asked: {case}");
                assert_eq!(
                    refresh_for_day_with_executor(root, "20261210", now, &no_model, &|| Ok(())),
                    Ok(RefreshOutcome::UpToDate),
                    "{case}"
                );
                assert_eq!(
                    run_quiet_tick(root, now, false, &|| Ok(())),
                    Ok(RefreshOutcome::UpToDate),
                    "{case}"
                );
                assert_eq!(glow_files(root), files, "{case}");
            }

            match before {
                Some(before) => fs::write(&path, before).unwrap(),
                None => fs::remove_file(&path).unwrap(),
            }
            assert_ne!(
                plan_post_discovery_action(root, now, false),
                PostDiscoveryAction::None,
                "{case}"
            );
            let asked = AtomicUsize::new(0);
            refresh_for_day_with_executor(
                root,
                "20261210",
                now,
                &|_: &GenerateRequest| {
                    asked.fetch_add(1, Ordering::SeqCst);
                    generated_ok(
                        json!({
                            "words": [{"word": "harbor walk", "importance": "high", "kind": "moment"}],
                            "refine": [],
                            "drop": []
                        })
                        .to_string(),
                    )
                },
                &|| Ok(()),
            )
            .unwrap();
            assert_eq!(asked.load(Ordering::SeqCst), 3, "{case}");
        }
    }
}

#[test]
fn hidden_places_and_deleted_recordings_stay_out_of_the_prompt() {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    let day = "20261210";
    write_places(
        root,
        json!([
            {"id": "p1", "latitude": 35.68, "longitude": -105.93, "name": "Old Mill", "hidden": true},
            {"id": "p2", "latitude": 35.78, "longitude": -105.83, "name": "Cedar Loft", "alias": "work"}
        ]),
    );
    write_experience(
        root,
        "personal",
        day,
        json!({
            "id": "exp_1",
            "primary_facet": "personal",
            "anchor_day": day,
            "started_at": "2026-12-10T10:00:00-07:00",
            "ended_at": "2026-12-10T11:00:00-07:00",
            "title": "Afternoon out",
            "summary": "Sketching with cedar tea.",
            "locations": ["Old Mill, Riverside", "Cedar Loft", "Harbor Garden"]
        }),
    );
    for (key, said) in [("090000_60", "wildflowers"), ("140000_60", "lanterns")] {
        fs::create_dir_all(root.join("chronicle").join(day).join("watch").join(key)).unwrap();
        write_activity(
            root,
            "personal",
            day,
            json!({
                "id": format!("act_{key}"),
                "stream": "watch",
                "activity": "social",
                "segments": [key],
                "description": format!("Talked about {said}.")
            }),
        );
    }
    let deleted = root.join("chronicle").join(day).join("watch/090000_60");
    fs::write(deleted.join("tombstone.json"), "{}").unwrap();

    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    let context = gather_day_context(root, day, &WordsLedger::default(), &catalog, &owner);
    let prompt = context.full_context.to_lowercase();
    for shown in ["harbor garden", "lanterns"] {
        assert!(prompt.contains(shown), "{shown}: {prompt}");
    }
    for private in ["old mill", "cedar loft", "wildflowers"] {
        assert!(!prompt.contains(private), "{private}: {prompt}");
    }
}

/// Ada, who is shown, Bob, who is blocked, Rob, who was merged into Bob, and
/// Cal, who a facet hides.
fn journal_with_people_kept_out_of_sight() -> tempfile::TempDir {
    let dir = init_journal("Samantha Lee", json!({}));
    let root = dir.path();
    let person = |id: &str, name: &str, blocked: bool| {
        let entity = json!({"id": id, "name": name, "type": "Person", "blocked": blocked});
        write_entity(root, id, entity, None);
    };
    person("ada_lark", "Ada Lark", false);
    person("bob_finch", "Bob Finch", true);
    person("cal_reed", "Cal Reed", false);
    let link = root.join("facets/personal/entities/cal_reed");
    fs::create_dir_all(&link).unwrap();
    fs::write(
        link.join("entity.json"),
        json!({"entity_id": "cal_reed", "detached": true, "detached_by": "hide"}).to_string(),
    )
    .unwrap();
    let merged = json!({"state": "merged", "successor": "bob_finch", "dir": "rob"});
    fs::write(
        root.join("entities/retired.json"),
        json!({"ids": {"rob": merged}}).to_string(),
    )
    .unwrap();
    dir
}

#[test]
fn someone_kept_out_of_sight_isnt_among_the_days_people_by_a_nickname() {
    let dir = journal_with_people_kept_out_of_sight();
    let root = dir.path();
    let owner = OwnerContext::load(root);
    let catalog = load_entity_catalog(root, &owner);
    assert!(!catalog.unreadable);
    let mut day = 20_261_200;
    for id in ["bob_finch", "rob", "cal_reed"] {
        for role in ["attendee", "heard"] {
            day += 1;
            let day = day.to_string();
            write_activity(
                root,
                "personal",
                &day,
                json!({
                    "id": "dinner",
                    "stream": "watch",
                    "activity": "social",
                    "description": "Dinner by the lake.",
                    "participation": [
                        {"name": "Finchy", "entity_id": id, "role": role},
                        {"name": "Addie", "entity_id": "ada_lark", "role": role},
                        {"name": "Theo", "role": role}
                    ]
                }),
            );
            let none = WordsLedger::default();
            let prompt = gather_day_context(root, &day, &none, &catalog, &owner).full_context;
            assert!(!prompt.contains("Finchy"), "{id} {role}: {prompt}");
            for shown in ["- Addie (", "- Theo ("] {
                assert!(prompt.contains(shown), "{id} {role}: {prompt}");
            }
        }
    }
}

#[test]
fn a_nickname_of_someone_kept_out_of_sight_is_no_word() {
    let dir = journal_with_people_kept_out_of_sight();
    let root = dir.path();
    // The words about the day name them too.
    write_activity(
        root,
        "personal",
        "20261210",
        json!({
            "id": "dinner",
            "stream": "watch",
            "activity": "social",
            "description": "Dinner with Finchy, Robert Finch, Calico and Addie, then cedar tea.",
            "participation": [
                {"name": "Finchy", "entity_id": "bob_finch", "role": "attendee"},
                {"name": "Robert Finch", "entity_id": "rob", "role": "mentioned"},
                {"name": "Calico", "entity_id": "cal_reed", "role": "heard"},
                {"name": "Speaker 2", "entity_id": "bob_finch", "role": "heard"},
                {"name": "Addie", "entity_id": "ada_lark", "role": "attendee"}
            ]
        }),
    );
    let ledger = WordsLedger {
        version: 1,
        last_tended_day: Some("20261209".to_owned()),
        entries: vec![
            learned("calico", WordKind::Person, None),
            learned("harbor walk", WordKind::Moment, None),
        ],
    };
    fs::create_dir_all(words_dir(root)).unwrap();
    fs::write(ledger_path(root), serde_json::to_vec(&ledger).unwrap()).unwrap();
    let state = WordsState {
        version: 1,
        last_tended_day: Some("20261209".to_owned()),
        ..WordsState::default()
    };
    fs::write(state_path(root), serde_json::to_vec(&state).unwrap()).unwrap();

    let picks = [
        ("finchy", "person"),
        ("robert finch", "person"),
        ("robert", "person"),
        ("finchy", "theme"),
        ("addie", "person"),
        ("cedar tea", "moment"),
    ]
    .map(|(word, kind)| json!({"word": word, "importance": "high", "kind": kind}));
    refresh_for_day_with_executor(
        root,
        "20261210",
        "2026-12-11T15:00:00Z".parse().unwrap(),
        &|_: &GenerateRequest| {
            generated_ok(json!({"words": picks, "refine": [], "drop": []}).to_string())
        },
        &|| Ok(()),
    )
    .unwrap();
    let words: Vec<String> =
        serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
    let words: BTreeSet<_> = words.iter().map(String::as_str).collect();
    assert_eq!(words, BTreeSet::from(["addie", "cedar tea", "harbor walk"]));
}

/// The word was learned while they were still shown, and the day being looked at
/// doesn't call them by it.
#[test]
fn a_nickname_learned_before_someone_was_hidden_goes_on_a_day_without_them() {
    let dir = journal_with_people_kept_out_of_sight();
    let root = dir.path();
    let day = |day: &str, description: &str, people: Value| {
        let dinner = json!({
            "id": "dinner", "stream": "watch", "activity": "social",
            "description": description, "participation": people,
        });
        write_activity(root, "personal", day, dinner);
    };
    let named = |name: &str, id: &str| json!([{"name": name, "entity_id": id, "role": "heard"}]);
    // `learned` words were first seen on the 1st and last on the 9th.
    day("20261201", "Dinner.", named("Calico", "cal_reed"));
    day("20261209", "Dinner.", named("Finchy", "bob_finch"));
    day("20261210", "Cedar tea.", named("Addie", "ada_lark"));
    let ledger = WordsLedger {
        version: 1,
        last_tended_day: Some("20261209".to_owned()),
        entries: vec![
            learned("calico", WordKind::Person, None),
            learned("finchy", WordKind::Person, None),
            learned("harbor walk", WordKind::Moment, None),
        ],
    };
    fs::create_dir_all(words_dir(root)).unwrap();
    fs::write(ledger_path(root), serde_json::to_vec(&ledger).unwrap()).unwrap();
    let state = WordsState {
        version: 1,
        last_tended_day: Some("20261209".to_owned()),
        ..WordsState::default()
    };
    fs::write(state_path(root), serde_json::to_vec(&state).unwrap()).unwrap();

    let asked = Arc::new(Mutex::new(String::new()));
    let seen = Arc::clone(&asked);
    refresh_for_day_with_executor(
        root,
        "20261210",
        "2026-12-11T15:00:00Z".parse().unwrap(),
        &move |request: &GenerateRequest| {
            *seen.lock().unwrap() = request_text(request).to_lowercase();
            let word = json!({"word": "cedar tea", "importance": "high", "kind": "moment"});
            generated_ok(json!({"words": [word], "refine": [], "drop": []}).to_string())
        },
        &|| Ok(()),
    )
    .unwrap();
    let asked = asked.lock().unwrap();
    assert!(asked.contains("harbor walk"), "{asked}");
    assert!(
        !asked.contains("finchy") && !asked.contains("calico"),
        "{asked}"
    );
    let words: Vec<String> =
        serde_json::from_slice(&fs::read(current_path(root)).unwrap()).unwrap();
    let words: BTreeSet<_> = words.iter().map(String::as_str).collect();
    assert_eq!(words, BTreeSet::from(["cedar tea", "harbor walk"]));
}

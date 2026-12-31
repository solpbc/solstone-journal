// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::{
    fs,
    path::{Path, PathBuf},
    sync::LazyLock,
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use jiff::{Span, ZonedDateTime};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::sync::{Mutex, MutexGuard};
use tower::ServiceExt;

use solstone_core_convey_http::window_catalog::ENGLISH;
use solstone_core_retention::policy::{policy_from_retention, policy_would_release};

#[cfg(all(test, unix, feature = "full-tests"))]
const STUB_EXECUTOR: &str = r#"#!/bin/sh
for _a in "$@"; do printf '%s\n' "$_a" >> "$ORACLE_STUB_LOG"; done
printf '%s\n' '--END--' >> "$ORACLE_STUB_LOG"
REG='{"marks":{"m-0001":{"class":"policy_raw_release","target":{"day":"20260810","stream":"tmux","dir":"090000_300","name":"audio.flac"}},"m-0002":{"class":"policy_raw_release","target":{"day":"20260811","stream":"screen","dir":"090000_120","name":"video.webm"}},"m-0003":{"class":"operator_request","target":{"day":"20260811","stream":"screen","dir":"090000_120","name":"other.webm"}}}}'
PLAN='{"skipped_segments":[{"stream":"tmux","day":"20260810","dir":"090000_300","reason":"held_by_operator"},{"stream":"screen","day":"20260811","dir":"090000_120","reason":"no_media"}],"unreadable_days":[]}'
if [ -n "$ORACLE_STUB_EXIT" ] && [ "$ORACLE_STUB_EXIT" != "0" ]; then
  printf '%s' "{\"marks\":$REG}"
  exit "$ORACLE_STUB_EXIT"
fi
if [ "$1" = "marks" ]; then
  printf '%s' "{\"marks\":$REG}"
else
  printf '%s' "{\"marks\":$REG,\"plan\":$PLAN}"
fi
"#;

static EXECUTOR_ENV_LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));

pub(crate) fn executor_env_guard() -> MutexGuard<'static, ()> {
    EXECUTOR_ENV_LOCK.blocking_lock()
}

/// Pin the environment so `solstone-retention` is provably unresolvable.
///
/// AC 15 generalized: any test that replays a recorded case whose expected
/// value depends on executor availability must establish that availability
/// itself, rather than inheriting whatever the host happens to have installed.
///
/// The caller must already hold [`executor_env_guard`]. This deliberately does
/// not take the lock itself so it can nest inside a test that has staged a
/// hostile ambient environment.
pub(crate) fn without_executor<T>(work: impl FnOnce() -> T) -> T {
    let empty = tempfile::Builder::new()
        .prefix("no-executor-")
        .tempdir()
        .expect("executor-free PATH directory");
    let binary = crate::retention_executor::BINARY;
    assert!(
        !empty.path().join(binary).exists(),
        "the pinned PATH directory must not contain {binary}"
    );
    let path = empty.path().display().to_string();
    temp_env::with_vars(
        [
            ("SOLSTONE_RETENTION_BIN", None),
            ("PATH", Some(path.as_str())),
            ("ORACLE_STUB_LOG", None),
            ("ORACLE_STUB_EXIT", None),
        ],
        work,
    )
}

// These variables are process-global. This lock keeps focused runs honest even
// without the Makefile's serialized test setting; temp-env restores all four
// variables on scope exit, including unwinding from a panic.
struct ExecutorEnvironment {
    _serialized: MutexGuard<'static, ()>,
}

impl ExecutorEnvironment {
    fn install<T>(
        binary: Option<&Path>,
        path: &Path,
        log: &Path,
        exit: Option<&str>,
        work: impl FnOnce() -> T,
    ) -> T {
        let guard = Self {
            _serialized: EXECUTOR_ENV_LOCK.blocking_lock(),
        };
        let binary = binary.map(|path| path.display().to_string());
        let path = path.display().to_string();
        let log = log.display().to_string();
        let result = temp_env::with_vars(
            [
                ("SOLSTONE_RETENTION_BIN", binary.as_deref()),
                ("PATH", Some(path.as_str())),
                ("ORACLE_STUB_LOG", Some(log.as_str())),
                ("ORACLE_STUB_EXIT", exit),
            ],
            work,
        );
        drop(guard);
        result
    }
}

struct Harness {
    root: TempDir,
    #[cfg(all(test, unix, feature = "full-tests"))]
    stub: PathBuf,
    log: PathBuf,
}

impl Harness {
    fn new(retention: &Value) -> Self {
        let root = tempfile::Builder::new()
            .prefix("retention-")
            .tempdir()
            .expect("space-free temp journal");
        assert!(!root.path().display().to_string().contains(' '));
        let config = json!({
            "setup": {"completed_at": 1_700_000_000_000_i64},
            "retention": retention,
        });
        write_json(root.path(), "config/journal.json", &config);
        seed_chronicle(root.path());
        #[cfg(all(test, unix, feature = "full-tests"))]
        let stub = root.path().join("stub-retention");
        #[cfg(all(test, unix, feature = "full-tests"))]
        fs::write(&stub, STUB_EXECUTOR.as_bytes()).expect("stub bytes");
        #[cfg(unix)]
        #[cfg(all(test, unix, feature = "full-tests"))]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).expect("stub mode");
        }
        let log = root.path().join("invocations.log");
        Self {
            root,
            #[cfg(all(test, unix, feature = "full-tests"))]
            stub,
            log,
        }
    }

    fn router(&self) -> Router {
        crate::test_support::shell_router(self.root.path())
    }

    fn media(&self) -> Value {
        let mut output = serde_json::Map::new();
        for relative in seeded_media_paths() {
            let bytes = fs::read(self.root.path().join(relative)).expect("seeded media");
            output.insert(relative.to_owned(), json!(short_digest(&bytes)));
        }
        Value::Object(output)
    }

    fn invocations(&self) -> Vec<Vec<String>> {
        self.sent_invocations()
            .into_iter()
            .map(normalize_argv)
            .collect()
    }

    /// Every invocation as the stub received it, dates and times included.
    fn sent_invocations(&self) -> Vec<Vec<String>> {
        let Ok(text) = fs::read_to_string(&self.log) else {
            return Vec::new();
        };
        let mut invocations = Vec::new();
        let mut current = Vec::new();
        for line in text.lines() {
            if line == "--END--" {
                if !current.is_empty() {
                    invocations.push(std::mem::take(&mut current));
                }
            } else {
                current.push(line.to_owned());
            }
        }
        if !current.is_empty() {
            invocations.push(current);
        }
        invocations
    }
}

fn write_json(root: &Path, relative: &str, value: &Value) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("parent")).expect("directory");
    fs::write(
        path,
        format!("{}\n", serde_json::to_string_pretty(value).expect("JSON")),
    )
    .expect("JSON write");
}

fn seed_chronicle(root: &Path) {
    let with_raw = root.join("chronicle/20260810/tmux/090000_300");
    let purged = root.join("chronicle/20260810/tmux/100000_300");
    let bare = root.join("chronicle/20260811/screen/090000_120");
    for path in [&with_raw, &purged, &bare] {
        fs::create_dir_all(path).expect("segment directory");
    }
    fs::write(with_raw.join("audio.flac"), vec![0_u8; 4096]).expect("audio");
    fs::write(with_raw.join("monitor_1_diff.png"), vec![0_u8; 2048]).expect("monitor");
    fs::write(with_raw.join("audio.jsonl"), b"{\"seeded\": true}\n").expect("sidecar");
    fs::write(purged.join("audio.jsonl"), b"{\"seeded\": true}\n").expect("purged sidecar");
    fs::write(bare.join("notes.md"), b"seeded\n").expect("notes");
    for name in ["tmux", "screen"] {
        write_json(
            root,
            &format!("streams/{name}.json"),
            &json!({"name":name,"seq":1}),
        );
    }
}

fn seeded_media_paths() -> [&'static str; 5] {
    [
        "chronicle/20260810/tmux/090000_300/audio.flac",
        "chronicle/20260810/tmux/090000_300/audio.jsonl",
        "chronicle/20260810/tmux/090000_300/monitor_1_diff.png",
        "chronicle/20260810/tmux/100000_300/audio.jsonl",
        "chronicle/20260811/screen/090000_120/notes.md",
    ]
}

fn short_digest(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
        .chars()
        .take(16)
        .collect()
}

fn normalize_argv(argv: Vec<String>) -> Vec<String> {
    let mut output = Vec::new();
    let mut iter = argv.into_iter();
    while let Some(argument) = iter.next() {
        output.push(argument.clone());
        if let Some(value) = match argument.as_str() {
            "--journal" => Some("<JOURNAL_ROOT>"),
            "--today" => Some("<VOLATILE:today>"),
            "--now" => Some("<VOLATILE:now>"),
            _ => None,
        } {
            iter.next().expect("flag value");
            output.push(value.to_owned());
        }
    }
    output
}

pub(crate) fn run_async<T>(work: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(work)
}

fn request(method: &str, path: &str, sent: Option<&Value>) -> Request<Body> {
    let request = Request::builder().method(method).uri(path);
    match sent {
        Some(value) => request
            .header("content-type", "application/json")
            .body(Body::from(serde_json::to_vec(value).expect("request JSON")))
            .expect("request"),
        None => request.body(Body::empty()).expect("request"),
    }
}

async fn send(
    router: Router,
    method: &str,
    path: &str,
    sent: Option<&Value>,
) -> (StatusCode, Value) {
    let response = router
        .oneshot(request(method, path, sent))
        .await
        .expect("response");
    let status = response.status();
    let body = serde_json::from_slice(
        &to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body"),
    )
    .expect("JSON body");
    (status, body)
}

fn assert_corpus_response(
    case: &str,
    record: &Value,
    root: &Path,
    status: StatusCode,
    body: Value,
) {
    assert_eq!(
        status.as_u16(),
        record["status"].as_u64().expect("status") as u16,
        "{case}"
    );
    let (normalized, _) = crate::corpus::normalize(body, "", &root.display().to_string());
    assert_eq!(
        crate::corpus::digest(&normalized),
        record["digest"],
        "{case}"
    );
}

#[cfg(all(test, unix, feature = "full-tests"))]
fn stub_case<'a>(corpus: &'a Value, name: &str) -> &'a Value {
    &corpus["purge_stubbed"][format!("POST {name}")]
}

fn root_from_config(config: &Value) -> TempDir {
    let root = tempfile::Builder::new()
        .prefix("config-")
        .tempdir()
        .expect("temporary config root");
    write_json(root.path(), "config/journal.json", config);
    root
}

// This fixture executes a POSIX /bin/sh retention stub.
#[cfg(all(test, unix, feature = "full-tests"))]
#[test]
fn ac4_stubbed_purge_never_marks_on_a_non_releasing_policy() {
    let corpus = crate::test_support::corpus();
    let keep = [
        "stub.keep-policy",
        "stub.keep-policy.stream-filter",
        "stub.days-policy.unparseable",
        "stub.days-policy.zero",
        "stub.executor-refused",
        "stub.executor-halted",
    ];
    let release = [
        "stub.days-policy",
        "stub.days-policy.bool-true",
        "stub.processed-policy",
        "stub.keep-default.releasing-per-stream",
    ];
    assert_eq!(keep.len() + release.len(), 10);
    for name in keep.into_iter().chain(release) {
        let record = stub_case(&corpus, name);
        let harness = Harness::new(&record["retention_config"]);
        let exit = record["stub_exit_code"].as_str();
        ExecutorEnvironment::install(
            Some(&harness.stub),
            harness.root.path(),
            &harness.log,
            exit,
            || {
                run_async(send(
                    harness.router(),
                    "POST",
                    "/app/settings/api/storage/list",
                    Some(&record["sent"]),
                ))
            },
        );
        let invocations = harness.invocations();
        let verbs = invocations
            .iter()
            .map(|argv| argv.first().expect("verb").as_str())
            .collect::<Vec<_>>();
        let expected = record["executor_verbs"]
            .as_array()
            .expect("verbs")
            .iter()
            .map(Value::as_str)
            .collect::<Option<Vec<_>>>()
            .expect("string verbs");
        assert_eq!(verbs, expected, "{name} verb sequence");
        if keep.contains(&name) {
            assert_eq!(verbs, ["marks"], "{name} must never mark");
        } else {
            assert_eq!(verbs, ["marks", "mark"], "{name} must mark");
        }
    }
}

// This fixture executes a POSIX /bin/sh retention stub.
#[cfg(all(test, unix, feature = "full-tests"))]
#[test]
fn ac10_stubbed_purge_replays_recorded_status_and_digest() {
    let corpus = crate::test_support::corpus();
    for name in [
        "stub.keep-policy",
        "stub.keep-policy.stream-filter",
        "stub.days-policy",
        "stub.days-policy.bool-true",
        "stub.processed-policy",
        "stub.days-policy.unparseable",
        "stub.days-policy.zero",
        "stub.keep-default.releasing-per-stream",
        "stub.executor-refused",
        "stub.executor-halted",
    ] {
        let record = stub_case(&corpus, name);
        let harness = Harness::new(&record["retention_config"]);
        let exit = record["stub_exit_code"].as_str();
        let (status, body) = ExecutorEnvironment::install(
            Some(&harness.stub),
            harness.root.path(),
            &harness.log,
            exit,
            || {
                run_async(send(
                    harness.router(),
                    "POST",
                    "/app/settings/api/storage/list",
                    Some(&record["sent"]),
                ))
            },
        );
        assert_corpus_response(name, record, harness.root.path(), status, body.clone());
        match name {
            "stub.keep-policy" => assert_eq!(body["standing_total"], 2),
            "stub.keep-policy.stream-filter" => assert_eq!(body["standing_total"], 1),
            _ => {}
        }
    }
}

// This fixture executes a POSIX /bin/sh retention stub.
#[cfg(all(test, unix, feature = "full-tests"))]
#[test]
fn ac5_releasing_policy_argv_is_semantically_equal_to_the_corpus() {
    let corpus = crate::test_support::corpus();
    for name in [
        "stub.keep-default.releasing-per-stream",
        "stub.days-policy",
        "stub.days-policy.bool-true",
        "stub.processed-policy",
    ] {
        let record = stub_case(&corpus, name);
        let harness = Harness::new(&record["retention_config"]);
        ExecutorEnvironment::install(
            Some(&harness.stub),
            harness.root.path(),
            &harness.log,
            None,
            || {
                run_async(send(
                    harness.router(),
                    "POST",
                    "/app/settings/api/storage/list",
                    Some(&record["sent"]),
                ));
            },
        );
        let observed = harness.invocations();
        let expected = record["executor_invocations"]
            .as_array()
            .expect("invocations");
        let observed_policy = observed[1]
            .iter()
            .position(|argument| argument == "--policy")
            .map(|index| &observed[1][index + 1])
            .expect("observed policy");
        let expected_policy = expected[1]
            .as_array()
            .expect("expected argv")
            .iter()
            .position(|argument| argument == "--policy")
            .and_then(|index| expected[1][index + 1].as_str())
            .expect("expected policy");
        let observed_policy: Value = serde_json::from_str(observed_policy).expect("observed JSON");
        let expected_policy: Value = serde_json::from_str(expected_policy).expect("expected JSON");
        assert_eq!(observed_policy, expected_policy, "{name}");
        assert!(
            observed_policy["per_stream"].is_array(),
            "{name} pair array"
        );
        assert_eq!(
            observed_policy["default_rule"],
            expected_policy["default_rule"]
        );
        assert_eq!(
            observed_policy["minimum_age"],
            expected_policy["minimum_age"]
        );
        assert_eq!(observed_policy["enabled"], expected_policy["enabled"]);
    }
}

#[test]
fn the_listing_day_turns_at_the_journals_midnight() {
    // Each pair is the last second before midnight in the journal's zone and
    // midnight itself, and both instants share a UTC date.
    for (zone, before, after, days) in [
        (
            "America/Denver",
            "2026-11-17T06:59:59Z",
            "2026-11-17T07:00:00Z",
            ["2026-11-16", "2026-11-17"],
        ),
        (
            "Asia/Tokyo",
            "2026-11-16T14:59:59Z",
            "2026-11-16T15:00:00Z",
            ["2026-11-16", "2026-11-17"],
        ),
    ] {
        let root = root_from_config(&json!({"identity": {"timezone": zone}}));
        let day = |at: &str| {
            crate::retention::listing_day(root.path(), at.parse().expect("fixture instant"))
        };
        assert_eq!([day(before), day(after)], days, "{zone}");
    }
}

// This fixture executes a POSIX /bin/sh retention stub.
#[cfg(all(test, unix, feature = "full-tests"))]
#[test]
fn listing_originals_sends_the_journals_day_at_the_instant_it_sends() {
    // These zones are 25 hours apart, so their dates always differ and no
    // computer's own date can match both.
    for name in ["Pacific/Kiritimati", "Pacific/Pago_Pago"] {
        let retention = json!({"raw_media": "days", "raw_media_days": 7});
        let harness = Harness::new(&retention);
        write_json(
            harness.root.path(),
            "config/journal.json",
            &json!({
                "setup": {"completed_at": 1_700_000_000_000_i64},
                "identity": {"timezone": name},
                "retention": retention,
            }),
        );
        let (status, _body) = ExecutorEnvironment::install(
            Some(&harness.stub),
            harness.root.path(),
            &harness.log,
            None,
            || {
                run_async(send(
                    harness.router(),
                    "POST",
                    "/app/settings/api/storage/list",
                    Some(&json!({})),
                ))
            },
        );
        assert_eq!(status, StatusCode::OK, "{name}");
        let sent = harness.sent_invocations();
        let argument = |flag: &str| {
            let index = sent[1]
                .iter()
                .position(|argument| argument == flag)
                .expect("flag");
            sent[1][index + 1].as_str()
        };
        let now = argument("--now");
        assert_eq!(now.len(), "2026-11-17T07:00:00Z".len(), "{now}");
        let zone = solstone_core_time::zone(name).expect("fixture zone");
        let day = now
            .parse::<jiff::Timestamp>()
            .expect("UTC instant")
            .to_zoned_datetime(zone)
            .strftime("%Y-%m-%d")
            .to_string();
        assert_eq!(argument("--today"), day, "{name} at {now}");
    }
}

// This fixture executes a POSIX /bin/sh retention stub.
#[cfg(all(test, unix, feature = "full-tests"))]
#[test]
fn ac7_and_ac11_successful_purge_keeps_media_and_drops_unknown_skip_reasons() {
    let corpus = crate::test_support::corpus();
    for (name, record) in corpus["purge_stubbed"].as_object().expect("stubbed cases") {
        if record["status"] != 200 {
            continue;
        }
        let harness = Harness::new(&record["retention_config"]);
        let before = harness.media();
        let (status, body) = ExecutorEnvironment::install(
            Some(&harness.stub),
            harness.root.path(),
            &harness.log,
            None,
            || {
                run_async(send(
                    harness.router(),
                    "POST",
                    "/app/settings/api/storage/list",
                    Some(&record["sent"]),
                ))
            },
        );
        assert_eq!(status, StatusCode::OK, "{name}");
        assert_eq!(harness.media(), before, "{name} media bytes");
        assert_eq!(
            harness.media(),
            record["media_digests_after"],
            "{name} media digest"
        );
        if name == "POST stub.days-policy" {
            assert_eq!(body["held"], json!([]));
            assert_eq!(body["no_media"].as_array().map(Vec::len), Some(1));
        }
    }
}

// This fixture executes a POSIX /bin/sh retention stub.
#[cfg(all(test, unix, feature = "full-tests"))]
#[test]
fn ac9_refused_stub_receipts_preserve_media_and_carry_the_refusal_summary() {
    let corpus = crate::test_support::corpus();
    for name in ["stub.executor-refused", "stub.executor-halted"] {
        let record = stub_case(&corpus, name);
        let harness = Harness::new(&record["retention_config"]);
        let before = harness.media();
        let (status, body) = ExecutorEnvironment::install(
            Some(&harness.stub),
            harness.root.path(),
            &harness.log,
            record["stub_exit_code"].as_str(),
            || {
                run_async(send(
                    harness.router(),
                    "POST",
                    "/app/settings/api/storage/list",
                    Some(&record["sent"]),
                ))
            },
        );
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{name}");
        assert_eq!(body["reason_code"], "retention_refused");
        assert_eq!(
            body["detail"],
            "could not build the list: the retention tool refused without naming an entry."
        );
        assert_eq!(harness.media(), before, "{name} media bytes");
    }
}

#[test]
fn ac3_purge_without_an_executor_matches_refusal_records() {
    let corpus = crate::test_support::corpus();
    for (name, record) in corpus["purge"].as_object().expect("purge cases") {
        let harness = Harness::new(&record["retention_config"]);
        assert!(!harness.root.path().join("solstone-retention").exists());
        let before = harness.media();
        let sent = (!record["sent"].is_null()).then_some(&record["sent"]);
        let (status, body) =
            ExecutorEnvironment::install(None, harness.root.path(), &harness.log, None, || {
                run_async(send(
                    harness.router(),
                    "POST",
                    "/app/settings/api/storage/list",
                    sent,
                ))
            });
        assert_corpus_response(name, record, harness.root.path(), status, body.clone());
        assert!(
            harness.invocations().is_empty(),
            "{name} executor invocations"
        );
        assert_eq!(harness.media(), before, "{name} media bytes");
        assert_eq!(
            harness.media(),
            record["media_digests_after"],
            "{name} media digest"
        );
        if record["sent"].is_array() {
            assert_eq!(status, StatusCode::BAD_REQUEST, "{name}");
        } else {
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{name}");
            assert_eq!(body["detail"], record["normalized"]["detail"], "{name}");
        }
    }
}

// This fixture executes a POSIX /bin/sh retention stub.
#[cfg(all(test, unix, feature = "full-tests"))]
#[test]
fn ac14_true_days_releases_with_period_one() {
    let corpus = crate::test_support::corpus();
    let record = stub_case(&corpus, "stub.days-policy.bool-true");
    let harness = Harness::new(&record["retention_config"]);
    ExecutorEnvironment::install(
        Some(&harness.stub),
        harness.root.path(),
        &harness.log,
        None,
        || {
            run_async(send(
                harness.router(),
                "POST",
                "/app/settings/api/storage/list",
                Some(&record["sent"]),
            ));
        },
    );
    let invocations = harness.invocations();
    assert_eq!(
        invocations
            .iter()
            .map(|argv| argv[0].as_str())
            .collect::<Vec<_>>(),
        ["marks", "mark"]
    );
    let index = invocations[1]
        .iter()
        .position(|argument| argument == "--policy")
        .expect("policy flag");
    let policy: Value = serde_json::from_str(&invocations[1][index + 1]).expect("policy JSON");
    assert_eq!(policy["default_rule"]["period"], 1);
}

#[test]
fn ac2_per_stream_replaces_the_prior_map_including_tmux() {
    let corpus = crate::test_support::corpus();
    let record = &corpus["mutations"]["PUT storage.per-stream"];
    let root = root_from_config(&record["config_before"]);
    let (status, body) = run_async(send(
        crate::test_support::shell_router(root.path()),
        "PUT",
        "/app/settings/api/storage",
        Some(&record["sent"]),
    ));
    assert_corpus_response("PUT storage.per-stream", record, root.path(), status, body);
    let config: Value = serde_json::from_slice(
        &fs::read(root.path().join("config/journal.json")).expect("config after"),
    )
    .expect("config JSON");
    // The full conformance assertion already implies this, but the deletion is
    // the behavior this route must preserve, so state the absence directly.
    assert!(config["retention"]["per_stream"].get("tmux").is_none());
}

fn put_storage(root: &Path, sent: &Value) -> (StatusCode, Value) {
    run_async(send(
        crate::routes(root.to_owned()),
        "PUT",
        "/app/settings/api/storage",
        Some(sent),
    ))
}

fn config_file(root: &Path) -> Vec<u8> {
    fs::read(root.join("config/journal.json")).expect("config")
}

fn kept_streams(root: &Path) -> Value {
    let config: Value = serde_json::from_slice(&config_file(root)).expect("config JSON");
    config["retention"]["per_stream"].clone()
}

#[test]
fn one_streams_rule_is_changed_in_the_list_the_journal_has() {
    let rule = json!({"raw_media": "days", "raw_media_days": 14});
    let gone = json!({"raw_media": "keep", "raw_media_days": null});
    // What is held for the stream, what is sent, what is then stored, and what is read.
    for (held, sent, stored, read) in [
        (
            Some(&rule),
            json!({"raw_media": "processed"}),
            json!({"raw_media": "processed", "raw_media_days": 14}),
            Some(("processed", json!(14))),
        ),
        (
            Some(&rule),
            json!({"raw_media_days": 30}),
            json!({"raw_media": "days", "raw_media_days": 30}),
            Some(("days", json!(30))),
        ),
        (
            Some(&rule),
            json!({"raw_media_days": null}),
            json!({"raw_media": "days", "raw_media_days": null}),
            Some(("days", Value::Null)),
        ),
        (
            Some(&rule),
            json!({"raw_media": "days", "raw_media_days": 30}),
            json!({"raw_media": "days", "raw_media_days": 30}),
            Some(("days", json!(30))),
        ),
        (
            Some(&rule),
            json!({"raw_media": "keep", "raw_media_days": null}),
            gone.clone(),
            Some(("keep", Value::Null)),
        ),
        (
            Some(&rule),
            rule.clone(),
            rule.clone(),
            Some(("days", json!(14))),
        ),
        (
            Some(&rule),
            json!({}),
            rule.clone(),
            Some(("days", json!(14))),
        ),
        (Some(&rule), Value::Null, Value::Null, None),
        (
            None,
            json!({"raw_media": "processed", "raw_media_days": null}),
            json!({"raw_media": "processed", "raw_media_days": null}),
            Some(("processed", Value::Null)),
        ),
        (
            None,
            json!({"raw_media": "keep"}),
            json!({"raw_media": "keep"}),
            Some(("keep", Value::Null)),
        ),
        // Days alone are stored, and without a mode the stream keeps everything.
        (
            None,
            json!({"raw_media_days": 30}),
            json!({"raw_media_days": 30}),
            Some(("keep", json!(30))),
        ),
        (
            None,
            json!({"raw_media_days": null}),
            json!({"raw_media_days": null}),
            Some(("keep", Value::Null)),
        ),
        (None, json!({}), Value::Null, None),
        (None, Value::Null, Value::Null, None),
    ] {
        // One that isn't in the list of streams has a rule too.
        let mut streams = json!({"unlisted": gone});
        if let Some(rule) = held {
            streams["desk"] = rule.clone();
        }
        let root = root_from_config(
            &json!({"retention": {"raw_media": "processed", "per_stream": streams}}),
        );
        let before = config_file(root.path());
        let change = json!({"per_stream_change": {"desk": sent}});
        // The same change again is one that is so already.
        for again in [false, true] {
            let (status, body) = put_storage(root.path(), &change);
            assert_eq!(status, StatusCode::OK, "{held:?} {sent}");
            assert_eq!(
                body["per_stream_change_applied"], true,
                "{held:?} {sent} {again}"
            );
            let after = kept_streams(root.path());
            assert_eq!(body["retention"]["per_stream"], after);
            assert_eq!(
                after.get("desk"),
                Some(&stored).filter(|rule| !rule.is_null()),
                "{held:?} {sent}"
            );
            assert_eq!(after["unlisted"], gone);
        }
        if streams == kept_streams(root.path()) {
            assert_eq!(
                config_file(root.path()),
                before,
                "nothing to write: {held:?} {sent}"
            );
        }
        let (_, view) = run_async(send(
            crate::routes(root.path().to_owned()),
            "GET",
            "/app/settings/api/storage/config",
            None,
        ));
        let shown = view["retention"]["per_stream"].get("desk");
        let expected = read.map(|(mode, days)| json!({"raw_media": mode, "raw_media_days": days}));
        assert_eq!(shown, expected.as_ref(), "{held:?} {sent}");
    }
}

#[test]
fn a_streams_rule_is_saved_over_a_list_that_cannot_be_used() {
    let sent = json!({"per_stream_change": {"desk": {"raw_media": "keep"}, "tablet": null}});
    for retention in [
        json!({}),
        json!({"per_stream": null}),
        json!({"per_stream": "not a list"}),
        json!({"per_stream": {"desk": "not a rule"}}),
    ] {
        let root = root_from_config(&json!({"retention": retention}));
        assert_eq!(
            put_storage(root.path(), &sent).0,
            StatusCode::OK,
            "{retention}"
        );
        assert_eq!(
            kept_streams(root.path()),
            json!({"desk": {"raw_media": "keep"}}),
            "{retention}"
        );
    }
}

#[test]
fn a_bad_change_to_a_stream_is_refused_and_no_other_save_says_one_was_made() {
    let config = json!({"retention": {"per_stream": {"desk": {"raw_media": "keep"}}}});
    for sent in [
        json!({"per_stream_change": null}),
        json!({"per_stream_change": ["desk"]}),
        json!({"per_stream_change": {"desk": "keep"}}),
        json!({"per_stream_change": {"desk": {"raw_media": "some"}}}),
        json!({"per_stream_change": {"desk": {"raw_media": null}}}),
        json!({"per_stream_change": {"desk": {"mode": "keep"}}}),
        json!({"per_stream_change": {"desk": {"raw_media_days": 0}}}),
        json!({"per_stream_change": {"tablet": {"raw_media": "keep"}, "desk": {"raw_media_days": "x"}}}),
        json!({"per_stream_change": {"desk": null}, "per_stream": {}}),
    ] {
        let root = root_from_config(&config);
        let before = config_file(root.path());
        assert_eq!(
            put_storage(root.path(), &sent).0,
            StatusCode::BAD_REQUEST,
            "{sent}"
        );
        assert_eq!(config_file(root.path()), before, "{sent}");
    }
    for sent in [
        json!({"per_stream": {"tablet": {"raw_media": "keep"}}}),
        json!({"raw_media": "keep"}),
    ] {
        let root = root_from_config(&config);
        let (status, body) = put_storage(root.path(), &sent);
        assert_eq!(status, StatusCode::OK);
        assert!(body.get("per_stream_change_applied").is_none(), "{sent}");
    }
}

// Asked of the save itself: the routes don't let a request get as far as this.
#[test]
fn a_change_to_part_of_a_setting_leaves_a_config_that_was_cut_short_as_it_is() {
    let whole = json!({"retention": {"per_stream": {"desk": {"raw_media": "keep"}}}}).to_string();
    let cut = &whole.as_bytes()[..whole.len() / 2];
    for vision in [false, true] {
        let sent = if vision {
            json!({"category_change": {"social": {"importance": "low"}}})
        } else {
            json!({"per_stream_change": {"desk": null}})
        };
        let root = root_from_config(&json!({}));
        fs::write(root.path().join("config/journal.json"), cut).expect("config");
        let (journal, body) = (root.path().to_owned(), Body::from(sent.to_string()));
        let status = run_async(async {
            let body = to_bytes(body, usize::MAX).await.expect("body");
            let options = solstone_core_journal_io::LockOptions::default();
            let answer = if vision {
                crate::vision::update(ENGLISH, journal, options, body).await
            } else {
                crate::retention::update(ENGLISH, journal, options, body).await
            };
            answer.status()
        });
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{sent}");
        assert_eq!(config_file(root.path()), cut, "{sent}");
    }
}

#[test]
fn ac8_prune_unavailable_is_generic_while_purge_carries_the_tool_detail() {
    let corpus = crate::test_support::corpus();
    let purge_record = &corpus["purge"]["POST keep-policy.no-filter"];
    let prune_record = &corpus["mutations"]["POST prune-logs.dry-run"];
    let harness = Harness::new(&purge_record["retention_config"]);
    assert!(!harness.root.path().join("solstone-retention").exists());
    let (prune_status, prune_body, purge_status, purge_body) =
        ExecutorEnvironment::install(None, harness.root.path(), &harness.log, None, || {
            run_async(async {
                let prune = send(
                    harness.router(),
                    "POST",
                    "/app/settings/api/storage/prune-logs",
                    Some(&prune_record["sent"]),
                )
                .await;
                let purge = send(
                    harness.router(),
                    "POST",
                    "/app/settings/api/storage/list",
                    Some(&purge_record["sent"]),
                )
                .await;
                (prune.0, prune.1, purge.0, purge.1)
            })
        });
    assert_corpus_response(
        "POST prune-logs.dry-run",
        prune_record,
        harness.root.path(),
        prune_status,
        prune_body.clone(),
    );
    assert_eq!(
        crate::corpus::digest(&prune_body),
        prune_record["digest"].as_str().expect("prune digest")
    );
    assert_corpus_response(
        "POST keep-policy.no-filter",
        purge_record,
        harness.root.path(),
        purge_status,
        purge_body.clone(),
    );
    assert_ne!(prune_body, purge_body);
    assert!(
        prune_body["detail"]
            .as_str()
            .is_some_and(|detail| !detail.contains("solstone-retention"))
    );
    assert!(
        purge_body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("solstone-retention"))
    );
}

#[cfg(all(test, unix, feature = "full-tests"))]
#[test]
fn preview_and_cleanup_take_the_journals_day() {
    use solstone_core_retention::logs::{LogPolicy, plan};
    let now = "2026-03-02T01:00:00Z".parse().unwrap();
    for preview in [true, false] {
        let harness = Harness::new(&json!({}));
        write_json(
            harness.root.path(),
            "config/journal.json",
            &json!({
                "setup":{"completed_at":1}, "identity":{"timezone":"America/Denver"}
            }),
        );
        for day in ["20260129", "20260130"] {
            write_json(
                harness.root.path(),
                &format!("chronicle/{day}/health/test.jsonl"),
                &json!({}),
            );
        }
        let body = ExecutorEnvironment::install(
            Some(&harness.stub),
            harness.root.path(),
            &harness.log,
            None,
            || {
                run_async(async {
                    let response = crate::retention::prune_logs_at(
                        ENGLISH,
                        harness.root.path().to_owned(),
                        axum::body::Bytes::from(json!({"dry_run":preview,"days":30}).to_string()),
                        now,
                    )
                    .await;
                    serde_json::from_slice::<Value>(
                        &axum::body::to_bytes(response.into_body(), usize::MAX)
                            .await
                            .unwrap(),
                    )
                    .unwrap()
                })
            },
        );
        let calls = harness.sent_invocations();
        let args = &calls[0];
        let today = &args[args.iter().position(|arg| arg == "--today").unwrap() + 1];
        assert_eq!(today, "2026-03-01");
        assert_eq!(args.iter().any(|arg| arg == "--execute"), !preview);
        assert_eq!(body["cutoff_day"], "20260130");
        let nightly = plan(
            harness.root.path(),
            &LogPolicy {
                days: 30,
                enabled: true,
            },
            today.parse().unwrap(),
        );
        let targets = nightly.prunable.iter().map(|t| t.rel()).collect::<Vec<_>>();
        assert_eq!(targets, ["chronicle/20260129/health/test.jsonl"]);
    }
}

#[test]
fn prune_logs_disabled_is_a_noop_without_an_executor() {
    let harness = Harness::new(&json!({
        "journal_logs": {"enabled": false, "days": 14},
    }));
    assert!(!harness.root.path().join("solstone-retention").exists());
    let (status, body) =
        ExecutorEnvironment::install(None, harness.root.path(), &harness.log, None, || {
            run_async(send(
                harness.router(),
                "POST",
                "/app/settings/api/storage/prune-logs",
                Some(&json!({"dry_run": false})),
            ))
        });
    let cutoff_day = jiff::Timestamp::now()
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(
            harness.root.path(),
        ))
        .date()
        .checked_sub(Span::new().days(14))
        .expect("cutoff date")
        .strftime("%Y%m%d")
        .to_string();
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "enabled": false,
            "dry_run": false,
            "days": 14,
            "cutoff_day": cutoff_day,
            "files_deleted": 0,
            "dirs_deleted": 0,
            "bytes_freed": 0,
            "bytes_freed_human": "0 B",
            "by_class": {},
            "by_day": {},
            "retention_log": {},
            "errors": [],
            "audit_written": false,
            "partial_error": false,
        })
    );
    assert!(harness.invocations().is_empty());
}

#[test]
fn ac12_malformed_retention_writes_preserve_the_reference_asymmetry() {
    let corpus = crate::test_support::corpus();
    for name in [
        "PUT storage.retention",
        "PUT storage.journal-logs",
        "PUT storage.per-stream",
        "PUT storage.raw-days-true",
    ] {
        let record = &corpus["mutations_malformed"][name];
        let root = root_from_config(&record["config_before"]);
        let (status, body) = run_async(send(
            crate::test_support::shell_router(root.path()),
            record["method"].as_str().expect("method"),
            record["path"].as_str().expect("path"),
            Some(&record["sent"]),
        ));
        assert_corpus_response(name, record, root.path(), status, body);
        let after: Value = serde_json::from_slice(
            &fs::read(root.path().join("config/journal.json")).expect("config after"),
        )
        .expect("config JSON");
        assert_eq!(after, record["config_after"], "{name}");
        match name {
            "PUT storage.journal-logs" | "PUT storage.per-stream" => {
                assert_eq!(after["retention"]["raw_media"], "sometimes");
                assert_eq!(after["retention"]["raw_media_days"], "ninety");
            }
            "PUT storage.raw-days-true" => {
                assert_eq!(after["retention"]["raw_media"], "sometimes");
                assert_eq!(after["retention"]["raw_media_days"], true);
            }
            "PUT storage.retention" => {
                // This write overwrites both malformed fields, so it cannot
                // carry the signal and its malformed digest matches clean config.
            }
            _ => unreachable!("enumerated case"),
        }
    }
}

#[test]
fn ac6_policy_would_release_has_python_zero_polarity() {
    for (retention, expected) in [
        (
            json!({"raw_media":"days","raw_media_days":30,"empty_audio":"keep"}),
            true,
        ),
        (json!({"raw_media":"processed","empty_audio":"keep"}), true),
        (json!({"raw_media":"keep","empty_audio":"keep"}), false),
        (
            json!({"raw_media":"days","raw_media_days":0,"empty_audio":"keep"}),
            false,
        ),
        (
            json!({"raw_media":"days","raw_media_days":"ninety","empty_audio":"keep"}),
            false,
        ),
        (
            json!({"raw_media":"days","raw_media_days":-1,"empty_audio":"keep"}),
            false,
        ),
        (
            json!({"raw_media":"days","raw_media_days":true,"empty_audio":"keep"}),
            true,
        ),
        (
            json!({"raw_media":"days","raw_media_days":7.5,"empty_audio":"keep"}),
            false,
        ),
        (
            json!({"raw_media":"days","raw_media_days":" 30 ","empty_audio":"keep"}),
            true,
        ),
        (json!({"raw_media":"keep"}), true),
        (json!({"raw_media":"keep","empty_audio":"processed"}), true),
        (
            json!({"raw_media":"keep","empty_audio":"days","empty_audio_days":7}),
            true,
        ),
        (
            json!({"raw_media":"keep","empty_audio":"days","empty_audio_days":0}),
            false,
        ),
    ] {
        assert_eq!(
            policy_would_release(&policy_from_retention(
                retention.as_object().expect("retention")
            )),
            expected
        );
    }
}

#[test]
fn ordinary_raw_media_save_leaves_empty_audio_keep() {
    let root = root_from_config(&json!({
        "setup": {"completed_at": 1_700_000_000_000_i64},
        "retention": {
            "raw_media": "keep",
            "raw_media_days": null,
            "empty_audio": "keep",
            "empty_audio_days": null
        }
    }));
    let (status, _body) = run_async(send(
        crate::test_support::shell_router(root.path()),
        "PUT",
        "/app/settings/api/storage",
        Some(&json!({"raw_media": "days", "raw_media_days": 30})),
    ));
    assert_eq!(status, StatusCode::OK);
    let config: Value = serde_json::from_slice(
        &fs::read(root.path().join("config/journal.json")).expect("config after"),
    )
    .expect("config JSON");
    assert_eq!(config["retention"]["raw_media"], "days");
    assert_eq!(config["retention"]["raw_media_days"], 30);
    assert_eq!(config["retention"]["empty_audio"], "keep");
    assert_eq!(config["retention"]["empty_audio_days"], Value::Null);
}

#[test]
fn ac6_fractional_minimum_age_rounds_up() {
    let policy = policy_from_retention(
        json!({"raw_media":"days","raw_media_days":30,"raw_media_minimum_days":7.5})
            .as_object()
            .expect("retention"),
    );
    assert_eq!(policy.minimum_age.0, 8);
}

#[test]
fn ac5a_update_empty_audio_migrates_preserve_all_and_logs_action() {
    let root = root_from_config(&json!({
        "setup": {"completed_at": 1_700_000_000_000_i64},
        "retention": {
            "raw_media": "keep",
            "empty_audio": "processed"
        },
        "transcribe": {
            "preserve_all": false,
            "backend": "parakeet"
        }
    }));
    let (status, _body) = run_async(send(
        crate::test_support::shell_router(root.path()),
        "PUT",
        "/app/settings/api/storage",
        Some(&json!({"empty_audio": "keep"})),
    ));
    assert_eq!(status, StatusCode::OK);
    let config: Value = serde_json::from_slice(
        &fs::read(root.path().join("config/journal.json")).expect("config after"),
    )
    .expect("config JSON");
    assert_eq!(config["retention"]["empty_audio"], "keep");
    assert!(
        config
            .get("transcribe")
            .and_then(|t| t.get("preserve_all"))
            .is_none()
    );
    assert_eq!(config["transcribe"]["backend"], "parakeet");

    let day = ZonedDateTime::now().strftime("%Y%m%d").to_string();
    let action_log_path = root.path().join(format!("config/actions/{day}.jsonl"));
    let log_content = fs::read_to_string(action_log_path).expect("action log");
    let last_line = log_content.lines().last().expect("log line");
    let entry: Value = serde_json::from_str(last_line).expect("action log json");
    assert_eq!(entry["action"], "retention_update");
    let changed = entry["params"]["changed_fields"].as_object().unwrap();
    let changed_keys: std::collections::BTreeSet<_> = changed.keys().cloned().collect();
    let expected_keys: std::collections::BTreeSet<_> = [
        "empty_audio".to_owned(),
        "transcribe.preserve_all".to_owned(),
    ]
    .into_iter()
    .collect();
    assert_eq!(changed_keys, expected_keys);
    assert_eq!(
        changed["empty_audio"],
        json!({"old": "processed", "new": "keep"})
    );
    assert_eq!(
        changed["transcribe.preserve_all"],
        json!({"old": false, "new": Value::Null})
    );
}

#[test]
fn ac5b_update_empty_audio_removes_preserve_all_even_if_empty_audio_unchanged() {
    let root = root_from_config(&json!({
        "setup": {"completed_at": 1_700_000_000_000_i64},
        "retention": {
            "raw_media": "keep",
            "empty_audio": "processed"
        },
        "transcribe": {
            "preserve_all": true
        }
    }));
    let (status, _body) = run_async(send(
        crate::test_support::shell_router(root.path()),
        "PUT",
        "/app/settings/api/storage",
        Some(&json!({"empty_audio": "processed"})),
    ));
    assert_eq!(status, StatusCode::OK);
    let config: Value = serde_json::from_slice(
        &fs::read(root.path().join("config/journal.json")).expect("config after"),
    )
    .expect("config JSON");
    assert_eq!(config["retention"]["empty_audio"], "processed");
    assert!(
        config
            .get("transcribe")
            .and_then(|t| t.get("preserve_all"))
            .is_none()
    );

    let day = ZonedDateTime::now().strftime("%Y%m%d").to_string();
    let action_log_path = root.path().join(format!("config/actions/{day}.jsonl"));
    let log_content = fs::read_to_string(action_log_path).expect("action log");
    let last_line = log_content.lines().last().expect("log line");
    let entry: Value = serde_json::from_str(last_line).expect("action log json");
    assert_eq!(entry["action"], "retention_update");
    assert!(
        entry["params"]["changed_fields"]
            .get("empty_audio")
            .is_none()
    );
    assert_eq!(
        entry["params"]["changed_fields"]["transcribe.preserve_all"],
        json!({"old": true, "new": Value::Null})
    );

    let (get_status, get_body) = run_async(send(
        crate::test_support::shell_router(root.path()),
        "GET",
        "/app/settings/api/storage/config",
        None,
    ));
    assert_eq!(get_status, StatusCode::OK);
    assert_eq!(get_body["retention"]["keep_empty_audio"], false);
}

#[tokio::test]
async fn maintenance_time_in_storage_settings_round_trips_only_valid_owner_edits() {
    let root = root_from_config(&json!({"setup": {"completed_at": 1_700_000_000_i64}}));
    let schedule_path = root.path().join("config/schedules.json");
    let custom = json!({"every":"hourly","cmd":["custom"]});
    write_json(
        root.path(),
        "config/schedules.json",
        &json!({
            "daily_time":"19:10", "weekly_time":"10:30", "custom":custom,
        }),
    );
    let router = crate::test_support::shell_router(root.path());
    let read = "/app/settings/api/storage/config";
    let write = "/app/settings/api/storage/maintenance-time";
    let (status, config) = send(router.clone(), "GET", read, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(config["maintenance_time"], "02:00");
    let (status, changed) = send(
        router.clone(),
        "PUT",
        write,
        Some(&json!({"maintenance_time":"04:35"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(changed["maintenance_time"], "04:35");
    let before = fs::read(&schedule_path).unwrap();
    let schedules: Value = serde_json::from_slice(&before).unwrap();
    assert_eq!(schedules["custom"], custom);
    assert_eq!(schedules["weekly_time"], "10:30");
    let (status, _) = send(
        router.clone(),
        "PUT",
        write,
        Some(&json!({"maintenance_time":"24:00"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(fs::read(&schedule_path).unwrap(), before);
    let (status, config) = send(router.clone(), "GET", read, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(config["maintenance_time"], "04:35");
    fs::write(&schedule_path, "{").unwrap();
    for time in ["05:00", "06:00"] {
        let (status, _) = send(
            router.clone(),
            "PUT",
            write,
            Some(&json!({"maintenance_time": time})),
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(fs::read(&schedule_path).unwrap(), b"{");
    }
    let (status, config) = send(router, "GET", read, None).await;
    assert_eq!(status, StatusCode::OK);
    assert!(config["maintenance_time"].is_null());
    assert_eq!(fs::read(&schedule_path).unwrap(), b"{");
    assert!(config["retention"].is_object());
}

#[test]
fn ac5c_update_rejects_invalid_empty_audio_values_and_preserves_file_bytes() {
    let initial_config = json!({
        "setup": {"completed_at": 1_700_000_000_000_i64},
        "retention": {"raw_media": "keep"}
    });
    let root = root_from_config(&initial_config);
    let initial_bytes = fs::read(root.path().join("config/journal.json")).expect("initial bytes");

    for invalid_value in [json!("days"), json!(1), json!("never")] {
        let (status, body) = run_async(send(
            crate::test_support::shell_router(root.path()),
            "PUT",
            "/app/settings/api/storage",
            Some(&json!({"empty_audio": invalid_value})),
        ));
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["reason_code"], "invalid_config_value");
        let current_bytes =
            fs::read(root.path().join("config/journal.json")).expect("current bytes");
        assert_eq!(current_bytes, initial_bytes);
    }
}

#[test]
fn ac5d_update_raw_media_keep_on_legacy_preserve_all_leaves_preserve_all() {
    let root = root_from_config(&json!({
        "setup": {"completed_at": 1_700_000_000_000_i64},
        "retention": {
            "raw_media": "processed"
        },
        "transcribe": {
            "preserve_all": true
        }
    }));
    let (status, _body) = run_async(send(
        crate::test_support::shell_router(root.path()),
        "PUT",
        "/app/settings/api/storage",
        Some(&json!({"raw_media": "keep"})),
    ));
    assert_eq!(status, StatusCode::OK);
    let config: Value = serde_json::from_slice(
        &fs::read(root.path().join("config/journal.json")).expect("config after"),
    )
    .expect("config JSON");
    assert_eq!(config["retention"]["raw_media"], "keep");
    assert_eq!(config["transcribe"]["preserve_all"], true);
}

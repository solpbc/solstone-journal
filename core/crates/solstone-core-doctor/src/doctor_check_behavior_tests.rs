// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::{
    args::DoctorArgs,
    context::CheckContext,
    output,
    registry::{self, Battery},
    run,
    vocabulary::{BacklogDays, CheckResult, ClientRegistryState, Platform, Severity, Status},
};
use solstone_core_sol_link::client_status::{
    ClientActivityState, ClientInspection, ClientLedgerUnavailable,
};
use solstone_core_system_health::MODALITY_INPUT_AGED_MS;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    time::{Duration, SystemTime},
};

#[derive(Debug, PartialEq, Eq)]
enum SnapshotEntry {
    File(Vec<u8>),
    Symlink(PathBuf),
    Directory,
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, SnapshotEntry> {
    fn visit(root: &Path, path: &Path, out: &mut BTreeMap<PathBuf, SnapshotEntry>) {
        let relative = path.strip_prefix(root).unwrap().to_path_buf();
        let metadata = fs::symlink_metadata(path).unwrap();
        if metadata.file_type().is_symlink() {
            out.insert(
                relative,
                SnapshotEntry::Symlink(fs::read_link(path).unwrap()),
            );
        } else if metadata.is_dir() {
            out.insert(relative, SnapshotEntry::Directory);
            let mut entries = fs::read_dir(path)
                .unwrap()
                .collect::<Result<Vec<_>, _>>()
                .unwrap();
            entries.sort_by_key(|entry| entry.path());
            for entry in entries {
                visit(root, &entry.path(), out);
            }
        } else if metadata.is_file() {
            out.insert(relative, SnapshotEntry::File(fs::read(path).unwrap()));
        }
    }
    let mut out = BTreeMap::new();
    if root.exists() {
        visit(root, root, &mut out);
    }
    out
}

// W3C names are standards-body vocabulary, not project-phase identifiers.
#[cfg(all(test, feature = "full-tests"))]
const W3C_CHECK_NAMES: &[&str] = &[
    "journal_sync",
    "journal_caught_up",
    "journal_sources_readable",
    "task_pace",
    "sense_dispatch",
    "brain",
    "capture_health",
    "client_binding",
    "client_delivery_stall",
    "client_ingest_health",
    "device_day_listing",
    "facet_routing",
    "client_transport_refusal",
    "orphan_segment_pdf",
    "default_stt_ready",
    "parakeet_cpp_stt_ready",
    "speakers_analyze_installation",
    "vad_runtime_ready",
    "skill_state",
    "unretryable_transcribe_input",
    "journal_durability",
    "journal_disk_space",
    "search_index",
];

#[cfg(all(test, feature = "full-tests"))]
const BASELINE_CHECK_NAMES: &[&str] = &[
    "backup_status",
    "task_queue_holds",
    #[cfg(any(unix, windows))]
    "storage_privacy",
    "config_dir_readable",
    "journal_dir_writable",
    "supervisor_conflict",
    "service_running",
    "launchd_stale_plist",
];

// The earlier check set landed before this branch. The classification cannot
// be derived from the registry alone and is listed explicitly to keep the
// partition assertion below self-policing.
#[cfg(all(test, feature = "full-tests"))]
const EARLIER_CHECK_NAMES: &[&str] = &[
    "disk_space",
    "service_identity",
    "local_bin_solstone_reachable",
];

fn fixture() -> crate::checks::test_support::StagedContext {
    let mut staged = crate::checks::test_support::context_with_prefix("check-");
    fs::create_dir_all(&staged.journal_path).unwrap();
    staged.hostname = "fixture-host".into();
    staged.service_status_timeout = Duration::from_millis(1);
    staged.parakeet_server_probe_override = Some(|_, _| Err("fixture unreachable".into()));
    staged
}
fn status(name: &str, context: &CheckContext) -> Status {
    result(name, context).status
}
fn result(name: &str, context: &CheckContext) -> CheckResult {
    let entry = registry::lookup(Battery::Journal, name).unwrap();
    if name == "brain" {
        return crate::checks::brain::run_with_clock(context, entry.check, || context.now).unwrap();
    }
    (entry.runner)(context, entry.check).unwrap()
}
fn write_client_fixture(context: &CheckContext, name: &str, value: serde_json::Value) {
    if value.get("enabled").and_then(serde_json::Value::as_bool) == Some(false)
        || value.get("revoked").and_then(serde_json::Value::as_bool) == Some(true)
    {
        return;
    }
    let link = context.journal_path.join("link");
    fs::create_dir_all(&link).unwrap();
    let authorization_path = link.join("authorized_clients.json");
    let activity_path = link.join("devices.json");
    let cid = name.to_owned();
    let label = value
        .get("name")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("unknown");
    let mut clients = fs::read(&authorization_path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Vec<serde_json::Value>>(&bytes).ok())
        .unwrap_or_default();
    clients
        .retain(|entry| entry.get("fingerprint").and_then(serde_json::Value::as_str) != Some(&cid));
    clients.push(serde_json::json!({
        "fingerprint": cid,
        "device_label": label,
        "paired_at": "2026-01-01T00:00:00Z",
        "instance_id": "fixture",
        "kind": "cert",
    }));
    fs::write(&authorization_path, serde_json::to_vec(&clients).unwrap()).unwrap();

    let mut activity = fs::read(&activity_path)
        .ok()
        .and_then(|bytes| {
            serde_json::from_slice::<serde_json::Map<String, serde_json::Value>>(&bytes).ok()
        })
        .unwrap_or_default();
    let rfc3339 = |timestamp| {
        solstone_core_time::utc_rfc3339(
            jiff::Timestamp::from_millisecond(timestamp).expect("fixture timestamp"),
        )
    };
    let last_seen = value
        .get("last_seen")
        .and_then(serde_json::Value::as_i64)
        .unwrap_or_else(|| context.now.as_millisecond());
    let mut entry = serde_json::json!({"last_seen_at": rfc3339(last_seen)});
    if let Some(last_accepted) = value
        .get("last_segment_received_at")
        .and_then(serde_json::Value::as_i64)
    {
        entry["last_accepted_ingest_at"] = rfc3339(last_accepted).into();
        entry["last_accepted_segment"] = serde_json::json!({"day": "20260101", "name": "fixture"});
    }
    if let Some(sources) = value.get("sources") {
        entry["sources"] = sources.clone();
    }
    if let Some(rejection) = value
        .get("health")
        .and_then(|health| health.get("ingest_rejection"))
    {
        let first = rejection
            .get("first_ts")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or_else(|| context.now.as_millisecond());
        let latest = rejection
            .get("latest_ts")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or_else(|| context.now.as_millisecond());
        entry["ingest_rejection"] = serde_json::json!({
            "reason_code": rejection.get("reason_code").and_then(serde_json::Value::as_str).unwrap_or("ingest_rejected"),
            "first": rfc3339(first),
            "latest": rfc3339(latest),
            "active_count": rejection.get("active_count").and_then(serde_json::Value::as_u64).unwrap_or(1),
        });
    }
    if let Some(refusal) = value
        .get("health")
        .and_then(|health| health.get("transport_refusal"))
    {
        let latest = refusal
            .get("latest_ts")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or_else(|| context.now.as_millisecond());
        entry["transport_refusal"] = serde_json::json!({
            "reason_code": refusal.get("reason_code").and_then(serde_json::Value::as_str).unwrap_or("stream_limit"),
            "first": rfc3339(latest),
            "latest": rfc3339(latest),
            "active_count": refusal.get("active_count").and_then(serde_json::Value::as_u64).unwrap_or(1),
        });
    }
    activity.insert(name.to_owned(), entry);
    fs::write(&activity_path, serde_json::to_vec(&activity).unwrap()).unwrap();
}
#[cfg(all(test, feature = "full-tests"))]
const DEVICE_DAY_LISTING_CID: &str =
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

#[cfg(all(test, feature = "full-tests"))]
/// A chain-advanced device stream bound to `(cid, "")`, the shape the ingest
/// routes read back for a linked device's manifest.
fn write_bound_device_stream(context: &CheckContext, name: &str, cid: &str) {
    let path = context.journal_path.join(format!("streams/{name}.json"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        serde_json::json!({
            "name": name,
            "kind": "observer",
            "host": null,
            "platform": null,
            "created_at": 1,
            "last_day": null,
            "last_segment": null,
            "seq": 1,
            "cid": cid,
            "source": "",
        })
        .to_string(),
    )
    .unwrap();
}

#[cfg(all(test, feature = "full-tests"))]
/// A segment in the bound stream whose durable ingest row names a different
/// segment than the directory it sits in: the manifest refuses the whole day.
fn write_mismatched_device_event(context: &CheckContext, stream: &str, cid: &str) {
    let day = context.now.strftime("%Y%m%d").to_string();
    let segment = context
        .journal_path
        .join("chronicle")
        .join(&day)
        .join(stream)
        .join("120000_60");
    fs::create_dir_all(&segment).unwrap();
    let event = solstone_core_callosum::DeviceIngestEvent {
        record_type: "device_ingest".to_owned(),
        record_version: 1,
        outcome: "ok".to_owned(),
        protocol_version: 3,
        cid: cid.to_owned(),
        source: String::new(),
        stream: stream.to_owned(),
        day: day.clone(),
        segment: "999999_1".to_owned(),
        files: vec![],
        meta: serde_json::Map::new(),
        extra: serde_json::Map::new(),
    };
    solstone_core_callosum::append_durable_event(
        &segment,
        &solstone_core_callosum::DurableEvent::DeviceIngest(event),
    )
    .unwrap();
}

fn write_unassessed_client(context: &CheckContext, name: &str, last_seen: i64) {
    write_client_fixture(
        context,
        "abcdefgh",
        serde_json::json!({
            "key": "abcdefgh-key", "name": name, "enabled": true,
            "created_at": 1, "last_seen": last_seen
        }),
    );
}
fn health(context: &CheckContext, day: &str, lines: &[&str]) {
    let directory = context
        .journal_path
        .join("chronicle")
        .join(day)
        .join("health");
    fs::create_dir_all(&directory).unwrap();
    fs::write(directory.join("001.jsonl"), lines.join("\n") + "\n").unwrap();
}
fn screen_segment(context: &CheckContext, day: &str) {
    let path = context
        .journal_path
        .join("chronicle")
        .join(day)
        .join("120000_60");
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("screen.jsonl"), "{}\n{\"timestamp\":0}\n").unwrap();
}
fn incomplete(context: &CheckContext, day: &str) {
    let path = context
        .journal_path
        .join("chronicle")
        .join(day)
        .join("health/stream.updated");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "stream\n").unwrap();
    // Windows refuses to set a file's times through a read-only handle.
    fs::OpenOptions::new()
        .write(true)
        .open(path)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(
            SystemTime::UNIX_EPOCH
                + Duration::from_millis((context.now.as_millisecond() - 1_000) as u64),
        ))
        .unwrap();
}
/// The journal speaks Swedish, which only Parakeet hears, so its checks apply.
#[cfg(all(test, feature = "full-tests"))]
fn config_backend(context: &CheckContext, backend: &str) {
    let path = context.journal_path.join("config/journal.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        format!(r#"{{"transcribe":{{"language":"sv","backend":"{backend}"}}}}"#),
    )
    .unwrap();
}
fn stage_brain_ready(context: &CheckContext) {
    let path = context.journal_path.join("health/brain.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let observed_at = "2025-12-31T23:59:00+00:00";
    let record = serde_json::json!({
        "schema_version": 1,
        "revision": 3,
        "aggregate_state": "ready",
        "reason_code": null,
        "active_lane": "none",
        "active_provider": "none",
        "active_model": null,
        "fingerprint_sha256": null,
        "checking": null,
        "evidence": {
            "configuration": {
                "status": "ok",
                "observed_at": observed_at,
                "expires_at": "2026-01-02T00:00:00+00:00"
            },
            "lane_prerequisites": null,
            "generate": null
        },
        "runtime_failure_marker": null,
        "diagnostic": {},
        "updated_at": observed_at,
    });
    fs::write(path, record.to_string()).unwrap();
}

fn stage_brain_checking(context: &CheckContext) -> solstone_core_brain::BrainRefreshPermit {
    let path = context.journal_path.join("config/journal.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, r#"{"providers":{"active":{"provider":"anthropic"}}}"#).unwrap();
    solstone_core_brain::begin_refresh(
        &context.journal_path,
        context.now,
        Some("0123456789abcdef".into()),
        None,
        false,
        None,
    )
    .unwrap()
    .expect("configured cloud provider starts a refresh and holds its lease")
}
#[cfg(all(test, feature = "full-tests"))]
#[cfg(unix)]
fn executable(path: &std::path::Path, body: &str) {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    use std::process::{Command, Stdio};

    // execve refuses an inode that any process still holds open for writing
    // (ETXTBSY). If this test process wrote the stub itself, a parallel test
    // that forks while the write descriptor is open hands a copy of it to its
    // child, which keeps it until that child execs; close-on-exec cannot
    // close it sooner, and a rename keeps the same inode, so the later exec
    // of the stub intermittently fails. A short-lived child writes the bytes
    // instead: this process never opens the stub for writing, so no fork of
    // it can carry a writer, and the child has exited before the stub is
    // renamed into place.
    let name = path.file_name().expect("executable name");
    let staging = path.with_file_name(format!("{}.staging", name.to_string_lossy()));
    let mut writer = Command::new("/bin/sh")
        .args(["-c", "cat > \"$1\"", "sh"])
        .arg(&staging)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    writer
        .stdin
        .take()
        .expect("stub writer stdin")
        .write_all(body.as_bytes())
        .unwrap();
    assert!(writer.wait().unwrap().success(), "stub writer failed");
    let mut permissions = fs::metadata(&staging).unwrap().permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&staging, permissions).unwrap();
    fs::rename(&staging, path).unwrap();
}
#[cfg(all(test, feature = "full-tests", unix))]
fn parakeet_ready_probe(_: &std::path::Path, _: Duration) -> Result<(), String> {
    Ok(())
}
#[cfg(all(test, feature = "full-tests", unix))]
fn parakeet_unreachable_probe(_: &std::path::Path, _: Duration) -> Result<(), String> {
    Err("fixture unreachable".into())
}
#[cfg(unix)]
fn speakers_binary_ready() -> Result<std::path::PathBuf, String> {
    Ok("/bin/sh".into())
}
#[cfg(unix)]
fn speakers_binary_missing() -> Result<std::path::PathBuf, String> {
    Err("fixture helper missing".into())
}
#[cfg(unix)]
fn speakers_model_ready(
    _: &str,
) -> Result<std::path::PathBuf, solstone_core_transcribe::TranscribeError> {
    Ok("/fixture/model.onnx".into())
}
fn args() -> DoctorArgs {
    DoctorArgs {
        verbose: false,
        json: false,
        jsonl: false,
        port: 5015,
        readiness: false,
    }
}

fn configure_daily_work(root: &Path, enabled: Option<&str>) {
    let (talent, apps) = solstone_core_system::daily_coverage::package_roots().unwrap();
    let overrides = solstone_core_system::daily_coverage::daily_configs(root, &talent, &apps)
        .unwrap()
        .into_iter()
        .map(|config| {
            let key = match config.key.split_once(':') {
                Some((app, name)) => format!("talent.{app}.{name}"),
                None => format!("talent.system.{}", config.key),
            };
            (
                key,
                serde_json::json!({"disabled": enabled != Some(config.key.as_str())}),
            )
        })
        .collect::<serde_json::Map<String, serde_json::Value>>();
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        serde_json::to_vec(&serde_json::json!({
            "identity":{"timezone":"UTC"}, "talent_overrides": overrides
        }))
        .unwrap(),
    )
    .unwrap();
}

fn stage_backlog_pending(context: &CheckContext) {
    // This fixture isolates segment backlog rather than daily evidence parsing.
    configure_daily_work(&context.journal_path, None);
    screen_segment(context, "20251231");
    health(
        context,
        "20251231",
        &[
            r#"{"event":"sense.complete","ts":1,"mode":"segment","stream":"_default","segment":"120000_60","density":"active"}"#,
        ],
    );
    incomplete(context, "20251231");
}

fn stage_raw_audio_pending(context: &CheckContext, modified: SystemTime) {
    // Isolate the raw-audio grace period from historical daily coverage.
    configure_daily_work(&context.journal_path, None);
    let path = context
        .journal_path
        .join("chronicle")
        .join("20251231")
        .join("120000_60");
    fs::create_dir_all(&path).unwrap();
    let audio = path.join("audio.wav");
    fs::write(&audio, b"fixture").unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&audio)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(modified))
        .unwrap();
    incomplete(context, "20251231");
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(unix)]
fn stage_parakeet_ready(context: &mut CheckContext, backend: &str) {
    config_backend(context, backend);
    let artifacts = solstone_core_system::provider_runtime::parakeet_cpp_artifacts_with_bin_dir_in(
        &context.journal_path,
        "linux",
        &context.host_arch,
        Some(&context.install_bin_dir),
        context.report_form.locale(),
    )
    .unwrap();
    fs::create_dir_all(artifacts.helper.parent().unwrap()).unwrap();
    fs::create_dir_all(artifacts.library_cpu.parent().unwrap()).unwrap();
    fs::create_dir_all(artifacts.library_vulkan.parent().unwrap()).unwrap();
    fs::create_dir_all(artifacts.model.parent().unwrap()).unwrap();
    executable(
        &artifacts.helper,
        "#!/bin/sh\nprintf '%s\\n' '{\"ok\":true,\"abi_version\":10,\"lib_version\":\"0.6.1\",\"backend\":\"cpu\"}'\n",
    );
    fs::write(&artifacts.library_cpu, "libcpu").unwrap();
    fs::write(&artifacts.library_vulkan, "libvulkan").unwrap();
    fs::write(&artifacts.model, "model").unwrap();
    context.parakeet_server_probe_override = Some(parakeet_ready_probe);
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(unix)]
fn stage_vad_runtime(context: &mut CheckContext, ready: bool) {
    let stub = context.install_bin_dir.join("vad-coverage-stub");
    fs::create_dir_all(stub.parent().unwrap()).unwrap();
    if ready {
        executable(
            &stub,
            "#!/bin/sh\nprintf '%s\\n' '{\"schema\":\"solstone-vad-error-v1\",\"reason\":\"malformed-request\",\"detail\":\"empty\"}'\nexit 64\n",
        );
    } else {
        executable(
            &stub,
            "#!/bin/sh\necho 'error while loading shared libraries: libonnxruntime.so.1: cannot open shared object file' >&2\nexit 127\n",
        );
    }
    inject_vad_probe(context, stub, Duration::from_secs(2));
}

#[cfg(unix)]
fn stage_speakers_analyze(context: &mut CheckContext, ready: bool) {
    context.speakers_analyze_resolvers = Some((
        if ready {
            speakers_binary_ready
        } else {
            speakers_binary_missing
        },
        speakers_model_ready,
    ));
}

#[cfg(unix)]
fn stage_router_skills(context: &mut CheckContext, broken: bool) {
    use std::os::unix::fs::symlink;

    let root = context.journal_path.parent().unwrap().join("checkout");
    let payload = root.join(solstone_core_journal::CHECKOUT_PAYLOAD_ROOT);
    for name in ["solstone", "journal"] {
        let source = payload.join("solstone/talent").join(name);
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("SKILL.md"), "x").unwrap();
    }
    for parent in [
        context.journal_path.join(".claude/skills"),
        context.journal_path.join(".agents/skills"),
    ] {
        fs::create_dir_all(&parent).unwrap();
        for name in ["solstone", "journal"] {
            let source = payload.join("solstone/talent").join(name);
            symlink(
                solstone_core_skill_state::expected_link_target(&source, &parent),
                parent.join(name),
            )
            .unwrap();
        }
    }
    context.checkout_root = Some(root);
    context.payload_root = Some(payload);
    if broken {
        let parent = context.journal_path.join(".claude/skills");
        fs::remove_file(parent.join("solstone")).unwrap();
    }
}

fn task_pace_with(tasks: serde_json::Value) -> CheckResult {
    task_pace_from_status(Some(serde_json::json!({
        "tract": "supervisor",
        "event": "status",
        "tasks": tasks,
    })))
}

fn task_pace_from_status(status: Option<serde_json::Value>) -> CheckResult {
    crate::checks::task_pace::from_status(
        crate::vocabulary::Check {
            name: "task_pace",
            severity: Severity::Advisory,
            platforms: &[Platform::Linux],
        },
        status.as_ref(),
    )
    .unwrap()
}

#[cfg(all(test, feature = "full-tests"))]
#[derive(Clone, Copy)]
enum SecondBranch {
    DifferentStatus,
    DifferentDetail,
}

#[cfg(all(test, feature = "full-tests"))]
fn staged_coverage_result(name: &str, ok: bool) -> CheckResult {
    let mut context = fixture();
    match name {
        "journal_sync" => {
            if !ok {
                fs::remove_dir_all(&context.journal_path).unwrap();
            }
        }
        "journal_caught_up" => {
            // Caught up needs a fresh, complete whole-journal inspection with
            // nothing owed; both branches have one, so the non-OK branch is the
            // recent backlog, not a missing inspection.
            solstone_core_system::work_inventory::WorkInventory {
                as_of_ms: context.now.as_millisecond(),
                complete: true,
                ..Default::default()
            }
            .publish(&context.journal_path)
            .unwrap();
            if !ok {
                stage_backlog_pending(&context);
            }
        }
        "journal_sources_readable" => {
            let path = context.journal_path.join("stats.json");
            let unreadable = if ok {
                serde_json::json!([])
            } else {
                serde_json::json!([{ "day": "20251231", "cause": "fixture damage" }])
            };
            fs::write(
                path,
                serde_json::to_vec(&serde_json::json!({
                    "generated_at": solstone_core_time::utc_rfc3339(context.now),
                    "evidence_unreadable_days": unreadable,
                    "segment_fold_failed_days": [],
                }))
                .unwrap(),
            )
            .unwrap();
        }
        "task_pace" => {
            return if ok {
                task_pace_with(serde_json::json!([{ "name":"index", "slow":false }]))
            } else {
                task_pace_from_status(None)
            };
        }
        "sense_dispatch" => {
            let status = if ok {
                serde_json::json!({"recent_error_count": 0})
            } else {
                serde_json::json!({
                    "recent_error_count": 1,
                    "last_error_reason": "lease_timeout"
                })
            };
            return crate::checks::sense_dispatch::from_status(
                registry::lookup(Battery::Journal, name).unwrap().check,
                &status,
            )
            .unwrap();
        }
        "brain" => {
            if ok {
                stage_brain_ready(&context);
            } else {
                let path = context.journal_path.join("health/brain.json");
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, "{").unwrap();
            }
        }
        "capture_health" => {
            let now = context.now.as_millisecond();
            if ok {
                write_client_fixture(
                    &context,
                    "abcdefgh",
                    serde_json::json!({"key":"abcdefgh-key","name":"phone","enabled":true,"created_at":1,"last_seen":now-1,"last_segment_received_at":now-1}),
                );
            } else {
                write_client_fixture(
                    &context,
                    "abcdefgh",
                    serde_json::json!({"key":"abcdefgh-key","name":"phone","enabled":true,"created_at":1,"last_seen":now-1,"last_segment_received_at":now-86_400_001,"health":{"ingest_rejection":{"active_count":1}}}),
                );
            }
        }
        "client_binding" => {
            if ok {
                write_client_fixture(
                    &context,
                    "abcdefgh",
                    serde_json::json!({"key":"abcdefgh-key","name":"phone","enabled":true,"created_at":1,"device_binding":{"device":format!("sha256:{}", "a".repeat(64)),"kind":"cert"}}),
                );
            }
        }
        "client_delivery_stall" => {
            let now = context.now.as_millisecond();
            if ok {
                write_client_fixture(
                    &context,
                    "abcdefgh",
                    serde_json::json!({"key":"abcdefgh-key","name":"phone","enabled":true,"created_at":1,"last_seen":now-1_000,"last_segment_received_at":now-1_000}),
                );
            } else {
                write_client_fixture(
                    &context,
                    "abcdefgh",
                    serde_json::json!({"key":"abcdefgh-key","name":"phone","enabled":true,"created_at":1,"last_seen":now-1_000,"last_segment_received_at":now-1_000}),
                );
                write_client_fixture(
                    &context,
                    "ijklmnop",
                    serde_json::json!({"key":"ijklmnop-key","name":"tablet","enabled":true,"created_at":1,"last_seen":now-1_000,"last_segment_received_at":now-21_600_001,"health":{"ingest_rejection":{"active_count":1}}}),
                );
            }
        }
        "facet_routing" => {
            write_sensed_segment(&context, "090000_300", true);
            if !ok {
                write_sensed_segment(&context, "091000_300", false);
            }
        }
        "device_day_listing" => {
            write_bound_device_stream(&context, "desk_01", DEVICE_DAY_LISTING_CID);
            if !ok {
                write_mismatched_device_event(&context, "desk_01", DEVICE_DAY_LISTING_CID);
            }
        }
        "client_ingest_health" => {
            write_unassessed_client(&context, "phone", context.now.as_millisecond() - 1);
            if !ok {
                write_client_fixture(
                    &context,
                    "abcdefgh",
                    serde_json::json!({"key":"abcdefgh-key","name":"phone","enabled":true,"created_at":1,"health":{"ingest_rejection":{"version":"1.2","summary":"bad payload","active_count":2}}}),
                );
            }
        }
        "client_transport_refusal" => {
            write_unassessed_client(&context, "phone", context.now.as_millisecond() - 1);
            if !ok {
                write_client_fixture(
                    &context,
                    "abcdefgh",
                    serde_json::json!({"key":"abcdefgh-key","name":"phone","enabled":true,"created_at":1,"health":{"transport_refusal":{"reason_code":"stream_limit","active_count":9}}}),
                );
            }
        }
        "orphan_segment_pdf" => {
            let chronicle = context.journal_path.join("chronicle");
            fs::create_dir_all(&chronicle).unwrap();
            if !ok {
                let path = chronicle.join(".dot/a/b/raw.pdf");
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, "pdf").unwrap();
            }
        }
        "default_stt_ready" => {
            if ok {
                #[cfg(unix)]
                stage_parakeet_ready(&mut context, "parakeet");
            } else {
                config_backend(&context, "whisper");
            }
        }
        "parakeet_cpp_stt_ready" => {
            if ok {
                #[cfg(unix)]
                stage_parakeet_ready(&mut context, "parakeet-cpp");
            }
        }
        "speakers_analyze_installation" => {
            #[cfg(unix)]
            stage_speakers_analyze(&mut context, ok);
        }
        "vad_runtime_ready" => {
            #[cfg(unix)]
            stage_vad_runtime(&mut context, ok);
        }
        "skill_state" => {
            #[cfg(unix)]
            stage_router_skills(&mut context, !ok);
        }
        "unretryable_transcribe_input" => {
            if !ok {
                let segment_dir = context.journal_path.join("chronicle/20260101/120000_60");
                fs::create_dir_all(&segment_dir).unwrap();
                let audio_jsonl = segment_dir.join("audio.jsonl");
                fs::write(
                    audio_jsonl,
                    format!(
                        "{{\"_solstone_processing\":{{\"handler\":\"{}\",\"state\":\"{}\",\"reason_code\":\"{}\"}}}}\n",
                        solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
                        solstone_core_processing_record::vocab::STATE_FAILED,
                        solstone_core_processing_record::vocab::REASON_CORRUPT_INPUT
                    ),
                )
                .unwrap();
            }
        }
        "journal_durability" => {
            if !ok {
                let health = context.journal_path.join("health");
                fs::create_dir_all(&health).unwrap();
                fs::write(health.join("catchup-state.wedged-1700000000.json"), b"{").unwrap();
            }
        }
        "journal_disk_space" => {
            context.journal_disk_status_probe = Some(if ok {
                |_| {
                    Some(solstone_core_system_health::JournalDiskStatus {
                        free_bytes: 50_000_000_000,
                        total_bytes: 100_000_000_000,
                        floor_bytes: 20_000_000_000,
                        percent_used: 50,
                        low: false,
                    })
                }
            } else {
                |_| {
                    Some(solstone_core_system_health::JournalDiskStatus {
                        free_bytes: 262_139_904,
                        total_bytes: 8_350_298_112,
                        floor_bytes: 2_087_574_528,
                        percent_used: 97,
                        low: true,
                    })
                }
            });
        }
        "search_index" => {
            if !ok {
                let index = context.journal_path.join("indexer");
                fs::create_dir_all(&index).unwrap();
                fs::write(index.join("journal.sqlite"), b"not a database").unwrap();
            }
        }
        _ => unreachable!("unknown W3C check {name}"),
    }
    result(name, &context)
}
#[test]
fn check_severity_table_matches_reference() {
    for (name, severity) in [
        ("journal_sync", Severity::Blocker),
        ("journal_caught_up", Severity::Advisory),
        ("journal_sources_readable", Severity::Advisory),
        ("task_pace", Severity::Advisory),
        ("sense_dispatch", Severity::Advisory),
        ("brain", Severity::Advisory),
        ("capture_health", Severity::Advisory),
        ("client_binding", Severity::Advisory),
        ("client_delivery_stall", Severity::Advisory),
        ("client_ingest_health", Severity::Advisory),
        ("device_day_listing", Severity::Advisory),
        ("facet_routing", Severity::Advisory),
        ("client_transport_refusal", Severity::Advisory),
        ("orphan_segment_pdf", Severity::Advisory),
        ("default_stt_ready", Severity::Advisory),
        ("parakeet_cpp_stt_ready", Severity::Advisory),
        ("speakers_analyze_installation", Severity::Blocker),
        ("vad_runtime_ready", Severity::Blocker),
        ("skill_state", Severity::Advisory),
        ("unretryable_transcribe_input", Severity::Advisory),
        ("journal_durability", Severity::Advisory),
        ("journal_disk_space", Severity::Advisory),
        ("search_index", Severity::Advisory),
    ] {
        assert_eq!(
            registry::lookup(Battery::Journal, name)
                .unwrap()
                .check
                .severity,
            severity
        );
    }
}
#[cfg(all(test, feature = "full-tests"))]
#[test]
fn fixture_covers_ok_and_non_ok_paths() {
    let coverage = [
        ("journal_sync", SecondBranch::DifferentStatus),
        ("journal_caught_up", SecondBranch::DifferentStatus),
        ("journal_sources_readable", SecondBranch::DifferentStatus),
        ("task_pace", SecondBranch::DifferentStatus),
        ("sense_dispatch", SecondBranch::DifferentStatus),
        ("brain", SecondBranch::DifferentStatus),
        ("capture_health", SecondBranch::DifferentStatus),
        // The Python reference reports both binding branches as OK; changing
        // the unbound stream branch into a warning would be a regression.
        ("client_binding", SecondBranch::DifferentDetail),
        ("client_delivery_stall", SecondBranch::DifferentStatus),
        ("client_ingest_health", SecondBranch::DifferentStatus),
        ("device_day_listing", SecondBranch::DifferentStatus),
        ("facet_routing", SecondBranch::DifferentStatus),
        ("client_transport_refusal", SecondBranch::DifferentStatus),
        ("orphan_segment_pdf", SecondBranch::DifferentStatus),
        ("default_stt_ready", SecondBranch::DifferentStatus),
        ("parakeet_cpp_stt_ready", SecondBranch::DifferentStatus),
        (
            "speakers_analyze_installation",
            SecondBranch::DifferentStatus,
        ),
        ("vad_runtime_ready", SecondBranch::DifferentStatus),
        ("skill_state", SecondBranch::DifferentStatus),
        (
            "unretryable_transcribe_input",
            SecondBranch::DifferentStatus,
        ),
        ("journal_durability", SecondBranch::DifferentStatus),
        ("journal_disk_space", SecondBranch::DifferentStatus),
        ("search_index", SecondBranch::DifferentStatus),
    ];
    let coverage_names = coverage
        .iter()
        .map(|(name, _)| *name)
        .collect::<std::collections::BTreeSet<_>>();
    let names = W3C_CHECK_NAMES
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        names, coverage_names,
        "every native W3C registry row needs AC1 coverage"
    );
    for name in W3C_CHECK_NAMES {
        assert!(
            registry::lookup(Battery::Journal, name).is_some(),
            "W3C check {name} is missing from the registry"
        );
    }
    let baseline_names = BASELINE_CHECK_NAMES
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    let earlier_names = EARLIER_CHECK_NAMES
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    for name in EARLIER_CHECK_NAMES {
        assert!(
            registry::lookup(Battery::Journal, name)
                .or_else(|| registry::lookup(Battery::JournalReadiness, name))
                .is_some(),
            "earlier check set check {name} is missing from the registry"
        );
    }
    assert!(baseline_names.is_disjoint(&earlier_names));
    assert!(baseline_names.is_disjoint(&names));
    assert!(earlier_names.is_disjoint(&names));
    let partition = baseline_names
        .union(&earlier_names)
        .copied()
        .chain(names.iter().copied())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        registry::union_names(),
        partition,
        "every registry check must be classified as baseline, earlier, or W3C"
    );
    // These rows stage their OK path with Unix-only fixtures (shell-script
    // helper stubs, the Linux parakeet cache layout, router skill links).
    // Windows answers them from the signed package and the resident, which
    // windows_parity_tests covers.
    let unix_staged = [
        "default_stt_ready",
        "parakeet_cpp_stt_ready",
        "speakers_analyze_installation",
        "vad_runtime_ready",
        "skill_state",
    ];
    for (name, kind) in coverage {
        if cfg!(not(unix)) && unix_staged.contains(&name) {
            continue;
        }
        let ok = staged_coverage_result(name, true);
        let second = staged_coverage_result(name, false);
        assert_eq!(ok.status, Status::Ok, "{name} OK branch: {}", ok.detail);
        match kind {
            SecondBranch::DifferentStatus => assert_ne!(
                second.status,
                Status::Ok,
                "{name} non-OK branch: {}",
                second.detail
            ),
            SecondBranch::DifferentDetail => {
                assert_eq!(second.status, Status::Ok, "{name}: {}", second.detail);
                assert_ne!(ok.detail, second.detail, "{name} branches must differ");
            }
        }
    }
}
#[test]
fn parakeet_cpp_required_states_are_distinct() {
    assert_eq!(status("parakeet_cpp_stt_ready", &fixture()), Status::Skip);
}
#[test]
fn default_stt_backend_platform_and_corrupt_config_matrix() {
    let c = fixture();
    fs::create_dir_all(c.journal_path.join("config")).unwrap();
    fs::write(c.journal_path.join("config/journal.json"), b"{").unwrap();
    assert_eq!(status("default_stt_ready", &c), Status::Fail);
}
#[test]
fn orphan_pdf_depth_transcript_and_dot_entry_matrix() {
    let c = fixture();
    let p = c.journal_path.join("chronicle/.dot/a/b/raw.pdf");
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, b"pdf").unwrap();
    assert_eq!(status("orphan_segment_pdf", &c), Status::Warn);
}
#[test]
fn orphan_pdf_is_found_in_a_default_stream_segment() {
    let c = fixture();
    let p = c
        .journal_path
        .join("chronicle/20260101/090000_300/original.pdf");
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, b"pdf").unwrap();
    let found = result("orphan_segment_pdf", &c);
    assert_eq!(found.status, Status::Warn);
    let expected: PathBuf = ["chronicle", "20260101", "090000_300", "original.pdf"]
        .iter()
        .collect();
    assert!(
        found.detail.contains(&expected.display().to_string()),
        "{}",
        found.detail
    );
}
#[test]
fn orphan_pdf_is_found_in_a_stream_segment() {
    let c = fixture();
    let p = c
        .journal_path
        .join("chronicle/20260101/import.document/090000_300/original.pdf");
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, b"pdf").unwrap();
    let found = result("orphan_segment_pdf", &c);
    assert_eq!(found.status, Status::Warn);
    let expected: PathBuf = [
        "chronicle",
        "20260101",
        "import.document",
        "090000_300",
        "original.pdf",
    ]
    .iter()
    .collect();
    assert!(
        found.detail.contains(&expected.display().to_string()),
        "{}",
        found.detail
    );
}
#[test]
fn extracted_pdf_is_not_reported_in_either_layout() {
    let c = fixture();
    for segment in [
        "chronicle/20260101/090000_300",
        "chronicle/20260101/import.document/100000_300",
    ] {
        let dir = c.journal_path.join(segment);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("original.pdf"), b"pdf").unwrap();
        fs::write(dir.join("document_transcript.md"), b"# doc\n").unwrap();
    }
    assert_eq!(status("orphan_segment_pdf", &c), Status::Ok);
}
#[test]
fn orphan_pdf_single_pass_parity_boundaries_and_isolation() {
    let c = fixture();
    let day = c.journal_path.join("chronicle").join("20260102");
    // 1. Suffixed direct segment with uppercase .PDF -> detected
    let direct_orphan = day.join("093000_300_summary");
    fs::create_dir_all(&direct_orphan).unwrap();
    fs::write(direct_orphan.join("scan.PDF"), b"pdf").unwrap();
    // 2. Sibling direct segment WITH transcript -> NOT detected (tests per-segment transcript isolation)
    let direct_done = day.join("094500_300");
    fs::create_dir_all(&direct_done).unwrap();
    fs::write(direct_done.join("done.pdf"), b"pdf").unwrap();
    fs::write(direct_done.join("x_transcript.md"), b"# done\n").unwrap();
    // 3. Non-segment depth-1 dirs (health, notes, word-attached foo090000_300) -> NOT detected
    for non_seg in ["health", "notes", "foo090000_300"] {
        let dir = day.join(non_seg);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("ignored.pdf"), b"pdf").unwrap();
    }
    // 4. Same-stream transcript isolation: paired + orphan siblings under import.document
    let stream_done = day.join("import.document").join("100000_300");
    fs::create_dir_all(&stream_done).unwrap();
    fs::write(stream_done.join("done.pdf"), b"pdf").unwrap();
    fs::write(stream_done.join("doc_transcript.md"), b"# ok\n").unwrap();
    let stream_orphan = day.join("import.document").join("101500_300");
    fs::create_dir_all(&stream_orphan).unwrap();
    fs::write(stream_orphan.join("orphan.pdf"), b"pdf").unwrap();
    // 5. Depth-3 subdir inside a direct segment -> parity preserved
    let nested = direct_done.join("sub");
    fs::create_dir_all(&nested).unwrap();
    fs::write(nested.join("nested.pdf"), b"pdf").unwrap();

    let found = result("orphan_segment_pdf", &c);
    assert_eq!(found.status, Status::Warn);
    let expect_direct: PathBuf = ["chronicle", "20260102", "093000_300_summary", "scan.PDF"]
        .iter()
        .collect();
    let expect_stream: PathBuf = [
        "chronicle",
        "20260102",
        "import.document",
        "101500_300",
        "orphan.pdf",
    ]
    .iter()
    .collect();
    let expect_nested: PathBuf = ["chronicle", "20260102", "094500_300", "sub", "nested.pdf"]
        .iter()
        .collect();
    assert!(
        found.detail.contains(&expect_direct.display().to_string()),
        "{}",
        found.detail
    );
    assert!(
        found.detail.contains(&expect_stream.display().to_string()),
        "{}",
        found.detail
    );
    assert!(
        found.detail.contains(&expect_nested.display().to_string()),
        "{}",
        found.detail
    );
    assert!(!found.detail.contains("done.pdf"), "{}", found.detail);
    assert!(!found.detail.contains("ignored.pdf"), "{}", found.detail);
}
#[cfg(unix)]
#[test]
fn orphan_pdf_single_pass_symlinks_and_unreadable_dirs() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    struct RestoreMode(PathBuf);
    impl Drop for RestoreMode {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
        }
    }
    let c = fixture();
    let day = c.journal_path.join("chronicle").join("20260103");
    let target_dir = c.journal_path.join("external");
    fs::create_dir_all(&target_dir).unwrap();
    let real_pdf = target_dir.join("linked.pdf");
    fs::write(&real_pdf, b"pdf").unwrap();
    let real_seg = target_dir.join("real_seg");
    fs::create_dir_all(&real_seg).unwrap();
    fs::write(real_seg.join("via_dir.pdf"), b"pdf").unwrap();

    // Symlinked PDF + broken PDF symlink in a stream segment
    let seg_a = day.join("import.document").join("110000_300");
    fs::create_dir_all(&seg_a).unwrap();
    symlink(&real_pdf, seg_a.join("linked.pdf")).unwrap();
    symlink(target_dir.join("missing.pdf"), seg_a.join("broken.pdf")).unwrap();
    // Symlinked segment dir
    symlink(&real_seg, day.join("import.document").join("111500_300")).unwrap();
    // Unreadable stream dir + unreadable segment dir skipped without hiding siblings
    let locked_stream = day.join("locked.stream");
    fs::create_dir_all(locked_stream.join("120000_300")).unwrap();
    fs::set_permissions(&locked_stream, fs::Permissions::from_mode(0o000)).unwrap();
    let _restore_stream = RestoreMode(locked_stream);
    let locked_seg = day.join("import.document").join("113000_300");
    fs::create_dir_all(&locked_seg).unwrap();
    fs::set_permissions(&locked_seg, fs::Permissions::from_mode(0o000)).unwrap();
    let _restore_seg = RestoreMode(locked_seg);

    let found = result("orphan_segment_pdf", &c);
    assert_eq!(found.status, Status::Warn);
    assert!(found.detail.contains("linked.pdf"), "{}", found.detail);
    assert!(found.detail.contains("via_dir.pdf"), "{}", found.detail);
    assert!(!found.detail.contains("broken.pdf"), "{}", found.detail);
}
#[test]
fn no_enabled_clients_skip_client_delivery_and_ingest_checks() {
    let c = fixture();
    for name in [
        "capture_health",
        "client_delivery_stall",
        "client_ingest_health",
        "client_transport_refusal",
    ] {
        assert_eq!(status(name, &c), Status::Skip);
    }
    let capture = result("capture_health", &c);
    let stall = result("client_delivery_stall", &c);
    assert_eq!(capture.client_delivery, stall.client_delivery);
    let facts = capture.client_delivery.as_ref().expect("facts");
    assert_eq!(facts.registry, ClientRegistryState::RegistryEmpty);
    assert!(facts.assessed.is_empty());
    assert!(facts.unassessed.is_empty());
}

fn write_device(
    context: &CheckContext,
    prefix: &str,
    name: &str,
    last_seen: i64,
    last_sent: Option<i64>,
) {
    let mut value = serde_json::json!({
        "key": format!("{prefix}-key"),
        "name": name,
        "enabled": true,
        "created_at": 1,
        "last_seen": last_seen,
    });
    if let Some(stamp) = last_sent {
        value["last_segment_received_at"] = serde_json::json!(stamp);
    }
    write_client_fixture(context, prefix, value);
}

#[test]
fn lone_long_stop_is_informational() {
    let hour = 3_600_000;
    for (sent_age, seen_age) in [(89 * hour, 1_000), (25 * hour, 25 * hour)] {
        let c = fixture();
        let now = c.now.as_millisecond();
        write_device(
            &c,
            "abcdefgh",
            "phone",
            now - seen_age,
            Some(now - sent_age),
        );
        let capture = result("capture_health", &c);
        let stall = result("client_delivery_stall", &c);
        assert_eq!(capture.status, Status::Ok);
        assert_eq!(stall.status, Status::Ok);
    }
}

#[test]
fn active_peer_does_not_make_a_quiet_device_failed() {
    let hour = 3_600_000;
    for sent_age in [7 * hour, 25 * hour] {
        let c = fixture();
        let now = c.now.as_millisecond();
        write_device(&c, "abcdefgh", "alpha", now - 1_000, Some(now - 29_000));
        write_device(&c, "ijklmnop", "bravo", now - 1_000, Some(now - sent_age));
        let capture = result("capture_health", &c);
        let stall = result("client_delivery_stall", &c);
        assert_eq!(capture.status, Status::Ok);
        assert_eq!(stall.status, Status::Ok);
    }
}

#[test]
fn overnight_quiet_is_ok() {
    let c = fixture();
    let now = c.now.as_millisecond();
    let eight = 8 * 3_600_000;
    write_device(&c, "abcdefgh", "alpha", now - eight, Some(now - eight));
    write_device(&c, "ijklmnop", "bravo", now - eight, Some(now - eight));
    assert_eq!(status("capture_health", &c), Status::Ok);
    assert_eq!(status("client_delivery_stall", &c), Status::Ok);
}

#[test]
fn fleet_long_stop_is_informational() {
    let c = fixture();
    let now = c.now.as_millisecond();
    for (index, prefix) in ["abcdefgh", "ijklmnop", "qrstuvwx", "yzabcdef"]
        .into_iter()
        .enumerate()
    {
        write_device(
            &c,
            prefix,
            &format!("d{index}"),
            now - 200_000,
            Some(now - 41 * 3_600_000),
        );
    }
    assert_eq!(status("client_delivery_stall", &c), Status::Ok);
}

#[test]
fn no_assessed_skips_both_checks() {
    let c = fixture();
    write_unassessed_client(&c, "phone", c.now.as_millisecond() - 1);
    let capture = result("capture_health", &c);
    let stall = result("client_delivery_stall", &c);
    assert_eq!(capture.status, Status::Skip);
    assert_eq!(stall.status, Status::Skip);
    assert!(capture.detail.contains("rollup=no_senders"));
    assert_eq!(
        stall.detail,
        "the solstone app hasn't added anything to your journal yet"
    );
    assert_eq!(capture.client_delivery, stall.client_delivery);
    let facts = capture.client_delivery.as_ref().expect("facts");
    assert_eq!(facts.registry, ClientRegistryState::RegistryComplete);
    assert!(facts.assessed.is_empty());
    assert_eq!(facts.unassessed.len(), 1);
    assert_eq!(facts.unassessed[0].name, "phone");
    assert_eq!(facts.unassessed[0].reason, "awaiting_first_delivery");
}

#[test]
fn unassessed_residue_does_not_drag() {
    let c = fixture();
    let now = c.now.as_millisecond();
    write_unassessed_client(&c, "residue", now - 200_000);
    write_device(&c, "ijklmnop", "peer", now - 1, Some(now - 1_000));
    let capture = result("capture_health", &c);
    let stall = result("client_delivery_stall", &c);
    assert_eq!(capture.status, Status::Ok);
    assert_eq!(stall.status, Status::Ok);
    assert_eq!(capture.client_delivery, stall.client_delivery);
    let facts = capture.client_delivery.as_ref().expect("facts");
    assert_eq!(facts.registry, ClientRegistryState::RegistryComplete);
    assert_eq!(facts.assessed.len(), 1);
    assert_eq!(facts.assessed[0].name, "peer");
    assert_eq!(facts.unassessed.len(), 1);
    assert_eq!(facts.unassessed[0].name, "residue");
    assert_eq!(facts.unassessed[0].reason, "awaiting_first_delivery");
    assert_eq!(facts.unassessed[0].reach, "offline");
}

#[test]
fn delivery_facts_distinguish_remaining_tokens() {
    let now_offset = |context: &CheckContext, delta: i64| context.now.as_millisecond() - delta;

    let invalid = fixture();
    write_client_fixture(
        &invalid,
        "abcdefgh",
        serde_json::json!({
            "key": "abcdefgh-key",
            "name": "bad",
            "enabled": true,
            "created_at": 1,
            "last_seen": now_offset(&invalid, 1),
            "last_segment_received_at": "not-a-stamp",
        }),
    );
    let capture = result("capture_health", &invalid);
    let stall = result("client_delivery_stall", &invalid);
    assert_eq!(capture.client_delivery, stall.client_delivery);
    let facts = capture.client_delivery.as_ref().expect("facts");
    assert_eq!(facts.registry, ClientRegistryState::RegistryComplete);
    assert!(facts.assessed.is_empty());
    assert_eq!(facts.unassessed.len(), 1);
    assert_eq!(facts.unassessed[0].name, "bad");
    assert_eq!(facts.unassessed[0].reason, "awaiting_first_delivery");

    let residue = fixture();
    write_client_fixture(
        &residue,
        "abcdefgh",
        serde_json::json!({
            "key": "abcdefgh-key",
            "name": "old",
            "enabled": true,
            "created_at": 1,
            "last_seen": now_offset(&residue, 200_000),
        }),
    );
    let capture = result("capture_health", &residue);
    let stall = result("client_delivery_stall", &residue);
    assert_eq!(capture.client_delivery, stall.client_delivery);
    let facts = capture.client_delivery.as_ref().expect("facts");
    assert_eq!(facts.unassessed.len(), 1);
    assert_eq!(facts.unassessed[0].name, "old");
    assert_eq!(facts.unassessed[0].reason, "awaiting_first_delivery");

    let partial = fixture();
    write_device(
        &partial,
        "abcdefgh",
        "peer",
        now_offset(&partial, 1),
        Some(now_offset(&partial, 1_000)),
    );
    let capture = result("capture_health", &partial);
    let stall = result("client_delivery_stall", &partial);
    assert_eq!(capture.client_delivery, stall.client_delivery);
    assert_eq!(
        capture.client_delivery.as_ref().expect("facts").registry,
        ClientRegistryState::RegistryComplete
    );

    let ineligible = fixture();
    write_client_fixture(
        &ineligible,
        "abcdefgh",
        serde_json::json!({
            "key": "abcdefgh-key",
            "name": "off",
            "enabled": false,
            "created_at": 1,
            "last_seen": now_offset(&ineligible, 1),
            "last_segment_received_at": now_offset(&ineligible, 1),
        }),
    );
    write_client_fixture(
        &ineligible,
        "ijklmnop",
        serde_json::json!({
            "key": "ijklmnop-key",
            "name": "gone",
            "enabled": true,
            "revoked": true,
            "created_at": 1,
            "last_seen": now_offset(&ineligible, 1),
            "last_segment_received_at": now_offset(&ineligible, 1),
        }),
    );
    let capture = result("capture_health", &ineligible);
    let stall = result("client_delivery_stall", &ineligible);
    assert_eq!(capture.client_delivery, stall.client_delivery);
    let facts = capture.client_delivery.as_ref().expect("facts");
    assert_eq!(facts.registry, ClientRegistryState::RegistryEmpty);
    assert!(facts.assessed.is_empty());
    assert!(facts.unassessed.is_empty());
}

#[test]
fn delivery_facts_match_across_checks_with_client_ledger() {
    let c = fixture();
    let now = c.now.as_millisecond();
    write_unassessed_client(&c, "residue", now - 1);
    write_device(&c, "ijklmnop", "peer", now - 1, Some(now - 1_000));
    let capture = result("capture_health", &c);
    let stall = result("client_delivery_stall", &c);
    assert_eq!(capture.status, Status::Ok);
    assert_eq!(stall.status, Status::Ok);
    let capture_facts = serde_json::to_value(&capture.client_delivery).unwrap();
    let stall_facts = serde_json::to_value(&stall.client_delivery).unwrap();
    assert_eq!(capture_facts, stall_facts);
    assert_eq!(capture_facts["registry"], "registry_complete");
    assert_eq!(capture_facts["assessed"][0]["name"], "peer");
    assert_eq!(capture_facts["unassessed"][0]["name"], "residue");
}

#[test]
fn lone_six_hour_gap_is_ok() {
    let c = fixture();
    let now = c.now.as_millisecond();
    write_device(&c, "abcdefgh", "phone", now - 1_000, Some(now - 21_600_001));
    assert_eq!(status("client_delivery_stall", &c), Status::Ok);
    assert_eq!(status("capture_health", &c), Status::Ok);
}

#[cfg(feature = "full-tests")]
#[test]
fn a_continued_stream_names_the_current_writer() {
    let c = fixture();
    let old = &format!("sha256:{DEVICE_DAY_LISTING_CID}");
    let current = format!("sha256:{}", "b".repeat(64));
    write_bound_device_stream(&c, "desk_01", old);
    write_mismatched_device_event(&c, "desk_01", &current);
    fs::write(
        c.journal_path.join("streams/continuity.json"),
        serde_json::json!({
            "version": 1, "streams": {"desk_01":{"source":"","writers":[old,current]}}
        })
        .to_string(),
    )
    .unwrap();
    let report = result("device_day_listing", &c);
    assert_eq!(report.status, Status::Warn, "{}", report.detail);
    assert!(report.detail.contains(&current), "{}", report.detail);
    write_client_fixture(&c, &current, serde_json::json!({"name":"old phone"}));
    fs::write(solstone_core_sol_link::client_descriptions_path(&c.journal_path), serde_json::json!({(current):{
        "protocol_version":1,"revision":1,"owner_label":"new phone","reported":null,"updated_at":null
    }}).to_string()).unwrap();
    let report = result("device_day_listing", &c);
    assert!(report.detail.contains("new phone"), "{}", report.detail);
}

#[test]
fn renamed_device_in_delivery_findings() {
    let c = fixture();
    write_client_fixture(
        &c,
        "abcdefgh",
        serde_json::json!({
            "name":"old name","last_seen": c.now.as_millisecond()-1,
            "health":{"ingest_rejection":{"active_count":1}, "transport_refusal":{"active_count":2,"reason_code":"stream_limit"}}
        }),
    );
    let path = solstone_core_sol_link::client_descriptions_path(&c.journal_path);
    fs::write(&path, serde_json::json!({"abcdefgh":{
        "protocol_version":1,"revision":1,"owner_label":"new name","reported":null,"updated_at":null
    }}).to_string()).unwrap();
    for expected in ["new name", "old name"] {
        for check in ["capture_health", "client_delivery_stall"] {
            let report = result(check, &c);
            assert_eq!(report.client_delivery.unwrap().assessed[0].name, expected);
            assert!(report.detail.contains(expected), "{}", report.detail);
        }
        for check in ["client_ingest_health", "client_transport_refusal"] {
            let report = result(check, &c);
            assert!(report.detail.contains(expected), "{}", report.detail);
        }
        fs::write(&path, b"invalid").unwrap();
    }
}

#[test]
fn rejection_without_last_sent_warns_capture() {
    let alone = fixture();
    write_client_fixture(
        &alone,
        "abcdefgh",
        serde_json::json!({
            "key":"abcdefgh-key","name":"rej","enabled":true,"created_at":1,
            "last_seen": alone.now.as_millisecond() - 1,
            "health":{"ingest_rejection":{"active_count":1}}
        }),
    );
    let capture = result("capture_health", &alone);
    let stall = result("client_delivery_stall", &alone);
    assert_eq!(capture.status, Status::Warn);
    assert_ne!(stall.status, Status::Skip);
    assert_eq!(stall.status, Status::Warn);
    assert!(capture.detail.contains("having trouble adding"));
    assert!(!capture.detail.contains("still running"));
    assert!(!capture.detail.contains("asleep"));
    assert_eq!(capture.client_delivery, stall.client_delivery);
    let facts = capture.client_delivery.as_ref().expect("facts");
    assert_eq!(facts.assessed.len(), 1);
    assert_eq!(facts.assessed[0].name, "rej");
    assert!(facts.unassessed.is_empty());

    let with_peer = fixture();
    let now = with_peer.now.as_millisecond();
    write_client_fixture(
        &with_peer,
        "abcdefgh",
        serde_json::json!({
            "key":"abcdefgh-key","name":"rej","enabled":true,"created_at":1,
            "last_seen": now - 1,
            "health":{"ingest_rejection":{"active_count":1}}
        }),
    );
    write_device(&with_peer, "ijklmnop", "peer", now - 1, Some(now - 1_000));
    assert_eq!(status("capture_health", &with_peer), Status::Warn);
}

#[test]
fn rejection_with_recent_delivery_warns_capture() {
    let c = fixture();
    let now = c.now.as_millisecond();
    write_client_fixture(
        &c,
        "abcdefgh",
        serde_json::json!({
            "key":"abcdefgh-key","name":"rej","enabled":true,"created_at":1,
            "last_seen": now - 1,
            "last_segment_received_at": now - 120_000,
            "health":{"ingest_rejection":{"active_count":1}}
        }),
    );
    assert_eq!(status("capture_health", &c), Status::Warn);
}

#[test]
fn unreadable_skip_is_not_never_sent() {
    let check = |name| registry::lookup(Battery::Journal, name).unwrap().check;
    let inspection = ClientInspection::LedgerUnavailable {
        reason: ClientLedgerUnavailable::Unreadable,
        activity: ClientActivityState::Missing,
    };
    let capture = crate::checks::capture_health::result_from_assessment(
        inspection.clone(),
        None,
        check("capture_health"),
    );
    let stall = crate::checks::client_delivery_stall::result_from_assessment(
        inspection,
        None,
        check("client_delivery_stall"),
    );
    assert_eq!(capture.status, Status::Skip);
    assert_eq!(stall.status, Status::Skip);
    assert!(capture.detail.contains("rollup=unknown"));
    assert_ne!(
        stall.detail,
        "the solstone app hasn't added anything to your journal yet"
    );
    assert_eq!(capture.client_delivery, stall.client_delivery);
    let facts = capture.client_delivery.as_ref().expect("facts");
    assert_eq!(facts.registry, ClientRegistryState::RegistryUnknown);
    assert!(facts.assessed.is_empty());
    assert!(facts.unassessed.is_empty());
}

#[test]
fn client_binding_skips_when_authorization_ledger_is_unavailable() {
    let context = fixture();
    let ledger = context.journal_path.join("link/authorized_clients.json");
    fs::create_dir_all(&ledger).unwrap();

    let row = result("client_binding", &context);

    assert_eq!(row.status, Status::Skip);
    assert_eq!(
        row.detail,
        "device records unavailable: authorized client ledger unavailable: Unreadable"
    );
}

#[test]
fn a_turned_away_request_and_a_rejected_upload_are_separate_findings() {
    // The whole point. Before this, a device whose requests the door turned
    // away was reported by nothing at all, so the only visible signal was the
    // client's own "can't reach your journal" -- the same thing a dead network
    // produces. These two checks must not collapse into each other.
    let context = fixture();
    write_client_fixture(
        &context,
        "abcdefgh",
        serde_json::json!({
            "key":"abcdefgh-key", "name":"phone", "enabled":true, "created_at":1,
            "health":{"transport_refusal":{"reason_code":"stream_limit","active_count":9}}
        }),
    );

    let refusal = result("client_transport_refusal", &context);
    assert_eq!(refusal.status, Status::Warn);
    assert_eq!(
        refusal.detail,
        "device phone had requests turned away: stream_limit, 9x through 2026-01-01"
    );

    // The negative control: nothing was rejected at ingest, so the sibling
    // check stays quiet. A refusal that also tripped that one would be
    // reporting the wrong cause.
    assert_eq!(result("client_ingest_health", &context).status, Status::Ok);
}

#[test]
fn a_journal_that_turned_nothing_away_says_so_rather_than_staying_silent() {
    let context = fixture();
    write_unassessed_client(&context, "phone", context.now.as_millisecond() - 1);

    let row = result("client_transport_refusal", &context);

    assert_eq!(row.status, Status::Ok);
    assert_eq!(
        row.detail,
        "no devices had requests turned away in the last 7 days"
    );
}

#[test]
fn a_refusal_older_than_a_week_no_longer_warns() {
    // The record is never cleared, so without a window a busy afternoon three
    // weeks ago still warned today. A refusal inside the week still does.
    let day_ms = 24 * 60 * 60 * 1000;
    let context = fixture();
    write_client_fixture(
        &context,
        "abcdefgh",
        serde_json::json!({
            "key":"abcdefgh-key", "name":"phone", "enabled":true, "created_at":1,
            "health":{"transport_refusal":{
                "reason_code":"stream_limit", "active_count":24,
                "latest_ts": context.now.as_millisecond() - 8 * day_ms
            }}
        }),
    );
    write_client_fixture(
        &context,
        "ijklmnop",
        serde_json::json!({
            "key":"ijklmnop-key", "name":"tablet", "enabled":true, "created_at":1,
            "health":{"transport_refusal":{
                "reason_code":"stream_limit", "active_count":3,
                "latest_ts": context.now.as_millisecond() - 6 * day_ms
            }}
        }),
    );

    let row = result("client_transport_refusal", &context);

    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.contains("device tablet"), "{}", row.detail);
    assert!(!row.detail.contains("device phone"), "{}", row.detail);
}

#[test]
fn client_ingest_health_formats_rejection_date_and_unknown_fallback() {
    let dated = fixture();
    write_client_fixture(
        &dated,
        "abcdefgh",
        serde_json::json!({
            "key":"abcdefgh-dated", "name":"dated", "enabled":true, "created_at":1,
            "health":{"ingest_rejection":{
                "version":"1.2", "summary":"bad payload", "active_count":2,
                "first_ts": dated.now.as_millisecond()
            }}
        }),
    );
    let row = result("client_ingest_health", &dated);
    assert_eq!(row.status, Status::Warn);
    assert_eq!(
        row.detail,
        "device dated failing ingest: ingest_rejected, 2x since 2026-01-01"
    );

    let unknown = fixture();
    write_client_fixture(
        &unknown,
        "abcdefgh",
        serde_json::json!({
            "key":"abcdefgh-unknown", "name":"unknown", "enabled":true, "created_at":1,
            "health":{"ingest_rejection":{
                "version":"1.2", "summary":"bad payload", "active_count":2
            }}
        }),
    );
    let row = result("client_ingest_health", &unknown);
    assert_eq!(row.status, Status::Warn);
    assert_eq!(
        row.detail,
        "device unknown failing ingest: ingest_rejected, 2x since 2026-01-01"
    );
}

#[test]
fn setup_json_and_jsonl_filters_receive_advisory_warning() {
    let context = fixture();
    // Only a journal that uses Parakeet is warned about it.
    fs::create_dir_all(context.journal_path.join("config")).unwrap();
    fs::write(
        context.journal_path.join("config/journal.json"),
        r#"{"transcribe":{"language":"sv"}}"#,
    )
    .unwrap();
    let warned = run(&args(), &context);
    let json = serde_json::json!({"checks": warned});
    let json_matches = json["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| matches!(row["status"].as_str(), Some("warn" | "fail")))
        .collect::<Vec<_>>();
    assert!(!json_matches.is_empty());
    assert!(
        json_matches
            .iter()
            .any(|row| row["name"] == "default_stt_ready")
    );
    let mut bytes = Vec::new();
    crate::output::emit_jsonl_to(&mut bytes, &warned, "2026-01-01T00:00:00Z", 0, 5015);
    let jsonl_matches = String::from_utf8(bytes)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .filter(|row| {
            row["event"] == "check.completed"
                && matches!(row["status"].as_str(), Some("warning" | "failed"))
        })
        .collect::<Vec<_>>();
    assert!(!jsonl_matches.is_empty());
    assert!(
        jsonl_matches
            .iter()
            .any(|row| row["name"] == "default_stt_ready")
    );

    let ok = vec![crate::vocabulary::make_result(
        crate::vocabulary::Check {
            name: "ok",
            severity: Severity::Advisory,
            platforms: &[Platform::Linux],
        },
        Status::Ok,
        "ok",
        None::<String>,
    )];
    let ok_json = serde_json::json!({"checks": ok});
    assert!(
        ok_json["checks"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| !matches!(row["status"].as_str(), Some("warn" | "fail")))
    );
}
#[test]
fn brain_unconstructible_snapshot_is_an_explicit_warning() {
    let context = fixture();
    let path = context.journal_path.join("health/brain.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "{").unwrap();
    let row = result("brain", &context);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.starts_with("unknown: "), "{}", row.detail);
}

#[test]
fn brain_missing_snapshot_renders_human_reason_not_raw_code() {
    let context = fixture();
    let row = result("brain", &context);
    assert_eq!(row.status, Status::Warn);
    assert_eq!(row.detail, "unknown: not checked yet");
    assert!(
        !row.detail.contains("brain_record_missing"),
        "{}",
        row.detail
    );
}

#[test]
fn brain_ready_and_checking_records_are_healthy() {
    let ready = fixture();
    stage_brain_ready(&ready);
    let row = result("brain", &ready);
    assert_eq!(row.status, Status::Ok, "{}", row.detail);
    assert_eq!(
        row.detail,
        "thinking is ready; state=ready; reason=ok; component=none; evidence_age=1m"
    );

    let checking = fixture();
    let _permit = stage_brain_checking(&checking);
    let row = result("brain", &checking);
    assert_eq!(row.status, Status::Ok, "{}", row.detail);
    assert_eq!(
        row.detail,
        "checking on thinking; state=checking; reason=checking now; component=none; evidence_age=unknown"
    );
}

#[test]
fn brain_refresh_after_battery_start_is_not_a_future_record() {
    let mut context = fixture();
    context.now = jiff::Timestamp::now();
    let _permit = stage_brain_checking(&context);
    context.now -= jiff::SignedDuration::from_secs(30);
    let entry = registry::lookup(Battery::Journal, "brain").unwrap();
    let row = (entry.runner)(&context, entry.check).unwrap();
    assert_eq!(row.status, Status::Ok, "{}", row.detail);
    assert!(row.detail.contains("state=checking"), "{}", row.detail);
}

#[test]
fn brain_clock_is_sampled_after_reading_the_record() {
    let mut context = fixture();
    context.now = jiff::Timestamp::now();
    let _permit = stage_brain_checking(&context);
    let path = context.journal_path.join("health/brain.json");
    let before = fs::read(&path).unwrap();
    let entry = registry::lookup(Battery::Journal, "brain").unwrap();
    let row = crate::checks::brain::run_with_clock(&context, entry.check, || {
        // Replacing the file here must not change the already-read snapshot.
        fs::write(&path, "{").unwrap();
        context.now + jiff::SignedDuration::from_secs(1)
    })
    .unwrap();
    assert_eq!(row.status, Status::Ok, "{}", row.detail);
    fs::write(path, before).unwrap();
}

#[test]
fn brain_fresh_clock_preserves_future_and_expiry_warnings() {
    let mut future = fixture();
    future.now = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
    let _permit = stage_brain_checking(&future);
    let entry = registry::lookup(Battery::Journal, "brain").unwrap();
    let row = (entry.runner)(&future, entry.check).unwrap();
    assert_eq!(row.status, Status::Warn, "{}", row.detail);
    assert!(
        row.detail.contains("the last check can't be read"),
        "{}",
        row.detail
    );

    let expired = fixture();
    stage_brain_ready(&expired);
    let row = crate::checks::brain::run_with_clock(&expired, entry.check, || {
        expired.now + jiff::SignedDuration::from_hours(24 * 2)
    })
    .unwrap();
    assert_eq!(row.status, Status::Warn, "{}", row.detail);
}

#[test]
fn task_pace_reports_a_current_wait_alongside_other_findings() {
    let at = jiff::Timestamp::now().as_millisecond() + 300_000;
    let wait = task_pace_from_status(Some(serde_json::json!({"thinking_retry_at_ms":at})));
    assert_eq!(wait.status, Status::Warn);
    assert!(wait.detail.contains("waiting a few minutes"));
    let both = task_pace_from_status(Some(serde_json::json!({
        "thinking_retry_at_ms":at, "tasks":[{"name":"index", "slow":true}]
    })));
    assert!(both.detail.contains("index") && both.detail.contains(&wait.detail));
    assert_eq!(
        task_pace_from_status(Some(serde_json::json!({"thinking_retry_at_ms":1}))).status,
        Status::Ok
    );
}

#[test]
fn task_pace_classifies_good_and_slow_injected_status() {
    let ok = task_pace_with(serde_json::json!([{ "name":"index", "slow":false }]));
    assert_eq!(ok.status, Status::Ok);
    assert_eq!(ok.detail, "tasks on pace");
    let warn = task_pace_with(serde_json::json!([{
        "name":"index", "slow":true, "duration_seconds":12, "max_runtime_seconds":10
    }]));
    assert_eq!(warn.status, Status::Warn);
    assert_eq!(warn.detail, "running long: index (12s of 10s cap)");
    assert_eq!(task_pace_from_status(None).status, Status::Skip);
}

#[test]
fn task_pace_malformed_slow_fields_warn() {
    let row = task_pace_with(serde_json::json!([{ "name": "index", "slow": true }]));
    assert_eq!(row.status, Status::Warn);
    assert_eq!(row.detail, "running long: index (0s of ?s cap)");
}

#[test]
fn task_pace_missing_status_skips() {
    let row = task_pace_from_status(None);
    assert_eq!(row.status, Status::Skip);
    assert_eq!(row.detail, "supervisor status unavailable");
}

#[test]
fn caught_up_native_backlog_fixture_states() {
    let clean = fixture();
    let row = result("journal_caught_up", &clean);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.starts_with("recent work checked"));
    assert_eq!(row.backlog_days, Some(BacklogDays::default()));

    let capped = fixture();
    health(
        &capped,
        "20251230",
        &[
            r#"{"event":"talent.fail","ts":1,"mode":"daily","name":"summary","reason_code":"provider_request_rejected"}"#,
        ],
    );
    // The property this fixture protects is that a legacy terminal log cannot
    // PROVE coverage, so assert that directly rather than through the backlog
    // count.  ⚠ The count moved deliberately: an unadopted day is
    // historical-unverified, which is the resting state for history that is
    // never regenerated, and reporting it as pending is a permanent warning
    // about work nothing will ever do.
    let legacy =
        solstone_core_system::daily_coverage::read_daily_coverage(&capped.journal_path, "20251230")
            .unwrap();
    assert_ne!(
        legacy.state,
        solstone_core_system::daily_coverage::CoverageState::Current,
        "legacy terminal logs cannot prove current daily coverage"
    );
    let row = result("journal_caught_up", &capped);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.contains("pending"), "{}", row.detail);

    let root = &capped.journal_path;
    configure_daily_work(root, Some("morning_briefing"));
    let coverage =
        solstone_core_system::daily_coverage::read_daily_coverage(root, "20251230").unwrap();
    let unit = coverage
        .units
        .iter()
        .find(|unit| unit.identity.name == "morning_briefing")
        .unwrap();
    let mut record = solstone_core_journal_io::DailyUnitRecord::new(
        unit.identity.clone(),
        &unit.evidence_revision,
        &unit.contract_digest,
    );
    record.status = solstone_core_journal_io::DailyUnitStatus::Capped;
    record.reason_code = Some("provider_request_rejected".into());
    record.failure_count = 1;
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let row = result("journal_caught_up", &capped);
    assert_eq!(row.status, Status::Warn);
    assert!(
        row.detail
            .starts_with("recent work checked; 1 day(s) completed with capped daily unit(s)")
    );

    let pending = fixture();
    stage_backlog_pending(&pending);
    let row = result("journal_caught_up", &pending);
    assert_eq!(row.status, Status::Warn);
    assert!(
        row.detail
            .starts_with("1 day(s) pending, 0 day(s) stuck; oldest outstanding 20251231")
    );
    // The days behind the count, in JSON and under the check in --verbose.
    let days = row.backlog_days.clone().expect("backlog days");
    assert_eq!(days.pending, ["20251231"]);
    assert!(days.stuck.is_empty() && days.unknown.is_empty());
    let json = serde_json::to_value(&row).unwrap();
    assert_eq!(
        json["backlog_days"]["pending"],
        serde_json::json!(["20251231"])
    );
    let mut text = Vec::new();
    crate::output::emit_text_to(&mut text, std::slice::from_ref(&row), true).unwrap();
    assert!(
        String::from_utf8(text)
            .unwrap()
            .contains("\n    pending: 20251231\n")
    );
    assert_eq!(
        row.fix.as_deref(),
        Some(
            "open status to see waiting work and any spending confirmation; reprocess a past day to give it priority after today"
        )
    );

    let fresh_audio = fixture();
    stage_raw_audio_pending(
        &fresh_audio,
        SystemTime::UNIX_EPOCH
            + Duration::from_millis((fresh_audio.now.as_millisecond() - 1_000) as u64),
    );
    let row = result("journal_caught_up", &fresh_audio);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.starts_with("recent work checked"));

    let aged_audio = fixture();
    stage_raw_audio_pending(
        &aged_audio,
        SystemTime::UNIX_EPOCH
            + Duration::from_millis(
                (aged_audio.now.as_millisecond() - MODALITY_INPUT_AGED_MS) as u64,
            ),
    );
    let row = result("journal_caught_up", &aged_audio);
    assert_eq!(row.status, Status::Warn);
    assert!(
        row.detail
            .starts_with("1 day(s) pending, 0 day(s) stuck; oldest outstanding 20251231")
    );
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(unix)]
fn write_sync_heartbeat_fixture(
    context: &CheckContext,
    run: &str,
    hostname: &str,
    pid: u32,
    wall: f64,
) -> String {
    use solstone_core_system::lifecycle::{HeartbeatV2, RunId, WriterId, v2_heartbeat_filename};
    let writer = WriterId::parse("26fefe26000000000000000000000000").unwrap();
    let run = RunId::parse(run).unwrap();
    let name = v2_heartbeat_filename(&writer, &run);
    let heartbeat = HeartbeatV2::new(
        writer,
        run,
        hostname.to_owned(),
        pid,
        wall.to_string(),
        "test".to_owned(),
        15,
        context.journal_path.display().to_string(),
    );
    let sync = context.journal_path.join("health/sync");
    fs::create_dir_all(&sync).unwrap();
    let path = sync.join(&name);
    fs::write(&path, serde_json::to_vec(&heartbeat).unwrap()).unwrap();
    // Older than the freshness window, so the rescan reads it as a quiet peer.
    fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .set_times(
            fs::FileTimes::new().set_modified(SystemTime::now() - Duration::from_secs(3_600)),
        )
        .unwrap();
    run.as_hex()
}

/// The journal's own running resident is the writer the doctor itself sits
/// beside; naming it as another writer tells the owner something false.
/// This test process stands in for the resident through the same boot record.
#[cfg(all(test, feature = "full-tests"))]
#[test]
#[cfg(unix)]
fn journal_sync_does_not_name_the_running_resident_as_another_writer() {
    use solstone_core_system::process::{
        InspectResult, ProcessInstanceSource, SystemProcessInstanceSource,
    };
    let mut context = fixture();
    context.now = jiff::Timestamp::now();
    let pid = std::process::id();
    let InspectResult::Present { instance, .. } = SystemProcessInstanceSource.inspect(pid) else {
        panic!("this test process is observable");
    };
    let health = context.journal_path.join("health");
    fs::create_dir_all(&health).unwrap();
    fs::write(health.join("supervisor.pid"), pid.to_string()).unwrap();
    fs::write(
        health.join("supervisor.start_time"),
        instance.birth.epoch_seconds().unwrap().to_string(),
    )
    .unwrap();
    let resident = solstone_core_system::lifecycle::recorded_live_resident(&context.journal_path)
        .expect("the recorded process is alive");
    let now = context.now.as_second() as f64;
    let own = write_sync_heartbeat_fixture(
        &context,
        "a91b234e4319ff66f869680d7ab8abd4",
        resident.hostname(),
        pid,
        now,
    );

    let row = result("journal_sync", &context);
    assert_eq!(row.status, Status::Ok, "{}", row.detail);
    assert_eq!(row.detail, "this computer only (fixture-host)");

    // Another machine's heartbeat is still named.
    let foreign = write_sync_heartbeat_fixture(
        &context,
        "0000000000000000000000000000000f",
        "other-machine",
        pid,
        now,
    );
    let row = result("journal_sync", &context);
    assert_eq!(row.status, Status::Ok, "{}", row.detail);
    assert!(row.detail.contains("other-machine"), "{}", row.detail);
    assert!(row.detail.contains(&foreign), "{}", row.detail);
    assert!(!row.detail.contains(&own), "{}", row.detail);

    // Without a live boot record nothing is left out.
    fs::write(health.join("supervisor.start_time"), "1").unwrap();
    fs::remove_file(context.journal_path.join("health/sync").join(format!(
        "solstone-v2-26fefe26000000000000000000000000-{foreign}.check"
    )))
    .unwrap();
    let row = result("journal_sync", &context);
    assert!(row.detail.contains(&own), "{}", row.detail);
}

// Not gated to one platform: every platform must be able to say whether a day
// that holds nothing is finished.
#[test]
fn caught_up_fresh_journal_days_with_nothing_to_process() {
    let fresh = fixture();
    fs::create_dir_all(fresh.journal_path.join("chronicle/20251231")).unwrap();
    health(
        &fresh,
        "20260101",
        &[r#"{"event":"supervisor.started","ts":1}"#],
    );
    let row = result("journal_caught_up", &fresh);
    assert_eq!(row.status, Status::Warn, "{}", row.detail);
    assert!(
        row.detail
            .contains("whole-journal inspection has not reported yet"),
        "{}",
        row.detail
    );

    // A day whose completion marker cannot be read is still reported as
    // undetermined rather than quietly counted as finished.
    let unreadable = fixture();
    let marker = unreadable
        .journal_path
        .join("chronicle/20251231/health/stream.updated");
    fs::create_dir_all(&marker).unwrap();
    let row = result("journal_caught_up", &unreadable);
    assert_eq!(row.status, Status::Warn);
    assert!(
        row.detail
            .starts_with("couldn't fully determine; 1 day(s) unknown")
    );
}

#[cfg(all(test, feature = "full-tests"))]
#[test]
#[cfg(unix)]
fn parakeet_cpp_fixture_states_are_distinct() {
    let not_applicable = fixture();
    let row = result("parakeet_cpp_stt_ready", &not_applicable);
    assert_eq!(row.status, Status::Skip);
    assert_eq!(
        row.detail,
        "configured backend is not parakeet-cpp; check not applicable"
    );

    let missing = fixture();
    config_backend(&missing, "parakeet-cpp");
    let missing_row = result("parakeet_cpp_stt_ready", &missing);
    assert_eq!(missing_row.status, Status::Warn);
    assert!(missing_row.detail.starts_with("parakeet-cpp check failed:"));
    assert_eq!(
        missing_row.fix.as_deref(),
        Some(
            "parakeet-cpp is not ready: download the speech model with solstone journal install-provider parakeet, or reinstall the journal if the bundled helper is missing"
        )
    );

    let generic = fixture();
    config_backend(&generic, "parakeet-cpp");
    let artifacts = solstone_core_system::provider_runtime::parakeet_cpp_artifacts_with_bin_dir_in(
        &generic.journal_path,
        "linux",
        "x86_64",
        Some(&generic.install_bin_dir),
        generic.report_form.locale(),
    )
    .unwrap();
    fs::create_dir_all(artifacts.helper.parent().unwrap()).unwrap();
    fs::create_dir_all(artifacts.library_cpu.parent().unwrap()).unwrap();
    fs::create_dir_all(artifacts.library_vulkan.parent().unwrap()).unwrap();
    fs::create_dir_all(artifacts.model.parent().unwrap()).unwrap();
    executable(&artifacts.helper, "#!/bin/sh\nexit 1\n");
    fs::write(&artifacts.library_cpu, "libcpu").unwrap();
    fs::write(&artifacts.library_vulkan, "libvulkan").unwrap();
    fs::write(&artifacts.model, "model").unwrap();
    let generic_row = result("parakeet_cpp_stt_ready", &generic);
    assert_eq!(generic_row.status, Status::Warn);
    assert_eq!(generic_row.detail, "parakeet-cpp binary cannot start");

    let openmp = fixture();
    config_backend(&openmp, "parakeet-cpp");
    let artifacts = solstone_core_system::provider_runtime::parakeet_cpp_artifacts_with_bin_dir_in(
        &openmp.journal_path,
        "linux",
        "x86_64",
        Some(&openmp.install_bin_dir),
        openmp.report_form.locale(),
    )
    .unwrap();
    fs::create_dir_all(artifacts.helper.parent().unwrap()).unwrap();
    fs::create_dir_all(artifacts.library_cpu.parent().unwrap()).unwrap();
    fs::create_dir_all(artifacts.library_vulkan.parent().unwrap()).unwrap();
    fs::create_dir_all(artifacts.model.parent().unwrap()).unwrap();
    executable(
        &artifacts.helper,
        "#!/bin/sh\necho 'stray stderr warning' >&2\nprintf '%s\\n' '{\"ok\":false,\"error_code\":\"openmp_runtime_unavailable\",\"backend\":\"cpu\",\"detail\":\"missing libgomp.so.1\"}'\nexit 69\n",
    );
    fs::write(&artifacts.library_cpu, "libcpu").unwrap();
    fs::write(&artifacts.library_vulkan, "libvulkan").unwrap();
    fs::write(&artifacts.model, "model").unwrap();
    let openmp_row = result("parakeet_cpp_stt_ready", &openmp);
    assert_eq!(openmp_row.status, Status::Warn);
    assert_eq!(
        openmp_row.detail,
        "parakeet-cpp cannot start: OpenMP runtime unavailable (libgomp.so.1)"
    );
    assert_eq!(
        openmp_row.fix.as_deref(),
        Some(
            "install the system OpenMP runtime that provides libgomp.so.1, then rerun solstone journal doctor"
        )
    );

    let mut unreachable = fixture();
    stage_parakeet_ready(&mut unreachable, "parakeet-cpp");
    unreachable.parakeet_server_probe_override = Some(parakeet_unreachable_probe);
    let unreachable_row = result("parakeet_cpp_stt_ready", &unreachable);
    assert_eq!(unreachable_row.status, Status::Warn);
    assert_eq!(
        unreachable_row.detail,
        "Parakeet helper not reachable: fixture unreachable"
    );

    unreachable.parakeet_server_probe_override = Some(parakeet_ready_probe);
    let ready = result("parakeet_cpp_stt_ready", &unreachable);
    assert_eq!(ready.status, Status::Ok);
    assert_eq!(
        ready.detail,
        "parakeet-cpp ready (bundled helper present, model installed, helper reachable)"
    );
}

#[cfg(all(test, feature = "full-tests"))]
#[test]
#[cfg(unix)]
fn default_stt_fixture_matrix_delegates_and_checks_coreml() {
    let other = fixture();
    config_backend(&other, "whisper");
    let row = result("default_stt_ready", &other);
    assert_eq!(row.status, Status::Skip);
    assert_eq!(
        row.detail,
        "configured backend is whisper; parakeet readiness not applicable"
    );

    let mut unsupported = fixture();
    config_backend(&unsupported, "parakeet");
    unsupported.host_arch = "riscv64".into();
    let row = result("default_stt_ready", &unsupported);
    assert_eq!(row.status, Status::Skip);
    assert_eq!(row.detail, "parakeet not supported on this platform");

    let mut linux_arm64 = fixture();
    linux_arm64.host_arch = "aarch64".into();
    stage_parakeet_ready(&mut linux_arm64, "parakeet");
    let arm64_delegated = result("default_stt_ready", &linux_arm64);
    let arm64_direct = linux_arm64.clone();
    config_backend(&arm64_direct, "parakeet-cpp");
    let arm64_direct_row = result("parakeet_cpp_stt_ready", &arm64_direct);
    assert_eq!(arm64_delegated.status, arm64_direct_row.status);
    assert_eq!(arm64_delegated.detail, arm64_direct_row.detail);

    let mut linux = fixture();
    config_backend(&linux, "parakeet");
    stage_parakeet_ready(&mut linux, "parakeet");
    let delegated = result("default_stt_ready", &linux);
    let direct_context = linux.clone();
    config_backend(&direct_context, "parakeet-cpp");
    let direct = result("parakeet_cpp_stt_ready", &direct_context);
    assert_eq!(delegated.status, direct.status);
    assert_eq!(delegated.detail, direct.detail);

    let mut coreml = fixture();
    config_backend(&coreml, "parakeet");
    coreml.platform = Platform::Darwin;
    coreml.host_arch = "arm64".into();
    let cache = solstone_core_journal_config::parakeet_coreml::default_parakeet_coreml_cache_dir(
        &coreml.home_dir,
    );
    fs::create_dir_all(&cache).unwrap();
    let model = cache.parent().unwrap().join("parakeet-tdt-0.6b-v3");
    for artifact in solstone_core_assets::catalog()
        .iter()
        .filter(|artifact| artifact.unit == "parakeet-coreml")
    {
        let path = model.join(artifact.filename);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "model").unwrap();
    }
    let sentinel = coreml
        .home_dir
        .join("Library/Application Support/solstone/parakeet/models/.install-complete");
    fs::write(sentinel, serde_json::json!({"schema_version":1,"backend":"parakeet","variant":"coreml","model_version":"v3","quantization":"fp32","fluidaudio_version":"x","platform":{"os":"darwin","arch":"arm64"},"cache_dir":cache}).to_string()).unwrap();
    let row = result("default_stt_ready", &coreml);
    assert_eq!(row.status, Status::Ok);
    assert!(row.detail.starts_with("parakeet model ready at "));

    let missing_coreml = fixture();
    let mut missing_coreml = missing_coreml;
    config_backend(&missing_coreml, "parakeet");
    missing_coreml.platform = Platform::Darwin;
    missing_coreml.host_arch = "arm64".into();
    let row = result("default_stt_ready", &missing_coreml);
    assert_eq!(row.status, Status::Warn);
    assert_eq!(
        row.fix.as_deref(),
        Some(
            "CoreML parakeet model is not downloaded — fetch it with: solstone journal install-models"
        )
    );

    let corrupt = fixture();
    let path = corrupt.journal_path.join("config/journal.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "{").unwrap();
    let row = result("default_stt_ready", &corrupt);
    assert_eq!(row.status, Status::Fail);
    assert_eq!(
        row.fix.as_deref(),
        Some("repair or restore config/journal.json from a backup")
    );
}

#[test]
#[cfg(unix)]
fn skill_state_fixture_branches() {
    use std::os::unix::fs::symlink;

    let mut installed = fixture();
    stage_router_skills(&mut installed, false);
    let root = installed.payload_root.clone().unwrap();
    let row = result("skill_state", &installed);
    assert_eq!(row.status, Status::Ok);
    assert_eq!(
        row.detail,
        "router skills solstone, journal are installed and current"
    );

    // Someone else's link is not ours to report, even under a name we once used.
    let claude = installed.journal_path.join(".claude/skills");
    symlink("elsewhere", claude.join("neighbor")).unwrap();
    symlink("elsewhere", claude.join("health")).unwrap();
    assert_eq!(result("skill_state", &installed).status, Status::Ok);

    // A different-depth symlinked journal path agrees with canonicalized expected link targets
    // (purely lexical comparison would see extra parent hops and misclassify as Foreign).
    let mut symlinked = installed.clone();
    let linked_journal = installed
        .journal_path
        .parent()
        .unwrap()
        .join("nested/deeper/linked-journal");
    fs::create_dir_all(linked_journal.parent().unwrap()).unwrap();
    symlink(&installed.journal_path, &linked_journal).unwrap();
    symlinked.journal_path = linked_journal;
    assert_eq!(result("skill_state", &symlinked).status, Status::Ok);

    // Installable-only (missing + outdated + retired stale) -> targets the journal path explicitly.
    let installable = installed.clone();
    fs::remove_file(claude.join("solstone")).unwrap();
    fs::remove_file(claude.join("journal")).unwrap();
    symlink("../../../solstone/talent/journal", claude.join("journal")).unwrap();
    symlink(
        "../../../solstone/apps/entities/talent/entities",
        claude.join("entities"),
    )
    .unwrap();
    let expected_cmd =
        solstone_core_skill_state::project_install_command(&installable.journal_path);
    let row = result("skill_state", &installable);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.contains("solstone missing at"), "{}", row.detail);
    assert!(row.detail.contains("journal outdated at"), "{}", row.detail);
    assert_eq!(row.detail.matches("stale router skill link at").count(), 1);
    assert!(row.detail.contains(&format!(
        "stale router skill link at {}",
        claude.join("entities").display()
    )));
    assert_eq!(
        row.fix.as_deref(),
        Some(format!("run {expected_cmd}").as_str())
    );

    // Mixed (installable + foreign conflict) -> mixed advice naming the conflict path and journal retry.
    fs::remove_file(claude.join("journal")).unwrap();
    symlink("foreign", claude.join("journal")).unwrap();
    let row = result("skill_state", &installable);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.contains("solstone missing at"), "{}", row.detail);
    assert!(
        row.detail.contains("journal points elsewhere at"),
        "{}",
        row.detail
    );
    let fix = row.fix.as_deref().expect("mixed fix");
    assert!(fix.contains(&expected_cmd), "{fix}");
    assert!(
        fix.contains(&claude.join("journal").display().to_string()),
        "{fix}"
    );
    assert!(fix.contains("aside"), "{fix}");
    assert_ne!(fix, "run solstone skills install --project .");

    // Conflict-only (foreign symlink + regular file) -> move-aside advice with both paths and retry.
    fs::remove_file(claude.join("entities")).unwrap();
    fs::write(claude.join("solstone"), "owner file").unwrap();
    let row = result("skill_state", &installable);
    assert_eq!(row.status, Status::Warn);
    let fix = row.fix.as_deref().expect("conflict fix");
    assert!(
        fix.contains(&claude.join("journal").display().to_string()),
        "{fix}"
    );
    assert!(
        fix.contains(&claude.join("solstone").display().to_string()),
        "{fix}"
    );
    assert!(fix.contains("aside"), "{fix}");
    assert!(fix.contains(&expected_cmd), "{fix}");
    assert!(!fix.contains("update the rest"), "{fix}");

    let mut blocked_ancestor = fixture();
    blocked_ancestor.payload_root = Some(root.clone());
    assert_eq!(
        result("skill_state", &blocked_ancestor).status,
        Status::Skip
    );
    fs::write(blocked_ancestor.journal_path.join(".agents"), "file").unwrap();
    let row = result("skill_state", &blocked_ancestor);
    assert_eq!(row.status, Status::Warn);
    assert!(row.fix.is_none());

    // Non-directory parent still reports a directory-read warning with fix: None.
    let mut blocked = fixture();
    blocked.payload_root = Some(root.clone());
    fs::create_dir_all(blocked.journal_path.join(".claude")).unwrap();
    fs::write(blocked.journal_path.join(".claude/skills"), "not a dir").unwrap();
    let row = result("skill_state", &blocked);
    assert_eq!(row.status, Status::Warn);
    assert!(row.fix.is_none(), "{:?}", row.fix);

    // Installed Linux/macOS layout resolves payload from install_bin_dir without checkout_root,
    // while Windows preserves Status::Skip.
    let mut packaged = fixture();
    let version_dir = packaged
        .journal_path
        .parent()
        .unwrap()
        .join("prefix/versions/2.0.124-bbbbbbbbbbbb");
    let share = version_dir.join("share");
    for name in ["solstone", "journal"] {
        let dir = share.join("solstone/talent").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("SKILL.md"), format!("# {name}\n")).unwrap();
    }
    for anchor in solstone_core_skill_state::PAYLOAD_LAYOUT_ANCHORS {
        let path = share.join(anchor);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "{}\n").unwrap();
    }
    let bin_dir = version_dir.join("bin");
    fs::create_dir_all(&bin_dir).unwrap();
    packaged.install_bin_dir = bin_dir;
    packaged.checkout_root = None;
    packaged.payload_root = None;
    fs::create_dir_all(packaged.journal_path.join(".claude/skills")).unwrap();
    symlink(
        "foreign-target",
        packaged.journal_path.join(".claude/skills/journal"),
    )
    .unwrap();
    for platform in [Platform::Linux, Platform::Darwin] {
        packaged.platform = platform;
        let row = result("skill_state", &packaged);
        assert_eq!(row.status, Status::Warn, "{platform:?}");
        assert!(
            row.detail.contains("journal points elsewhere at"),
            "{}",
            row.detail
        );
        let fix = row.fix.as_deref().expect("packaged fix");
        assert!(
            fix.contains(&solstone_core_skill_state::project_install_command(
                &packaged.journal_path
            )),
            "{fix}"
        );
    }
    packaged.platform = Platform::Windows;
    assert_eq!(result("skill_state", &packaged).status, Status::Skip);

    let no_root = fixture();
    assert_eq!(result("skill_state", &no_root).status, Status::Skip);
    let mut no_dirs = fixture();
    no_dirs.payload_root = Some(root);
    let row = result("skill_state", &no_dirs);
    assert_eq!(row.status, Status::Skip);
    assert_eq!(row.detail, "router skill directories are unavailable");
}

#[test]
#[cfg(unix)]
fn speakers_installation_uses_injected_resolvers() {
    let mut ready = fixture();
    stage_speakers_analyze(&mut ready, true);
    let row = result("speakers_analyze_installation", &ready);
    assert_eq!(row.status, Status::Ok);
    assert_eq!(row.detail, "speakers-analyze installation ready");

    stage_speakers_analyze(&mut ready, false);
    let row = result("speakers_analyze_installation", &ready);
    assert_eq!(row.status, Status::Fail);
    let repair = solstone_core_transcribe::speakers_analyze_repair_text();
    assert_eq!(
        row.detail,
        format!(
            "Speakers-analyze installation is incomplete (fixture helper missing). Repair: {repair}."
        )
    );
    assert_eq!(row.fix.as_deref(), Some(repair));
}

thread_local! {
    static VAD_SEAM: std::cell::RefCell<Option<crate::context::VadRuntimeProbeSeam>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(all(test, feature = "full-tests", unix))]
fn vad_injected_resolver() -> crate::context::VadRuntimeProbeSeam {
    VAD_SEAM.with(|slot| slot.borrow().clone().expect("injected VAD runtime seam"))
}

#[cfg(all(test, feature = "full-tests", unix))]
fn inject_vad_probe(context: &mut CheckContext, binary: PathBuf, timeout: Duration) {
    VAD_SEAM.with(|slot| {
        *slot.borrow_mut() = Some(crate::context::VadRuntimeProbeSeam { binary, timeout });
    });
    context.vad_runtime_probe = Some(vad_injected_resolver);
}

#[cfg(all(test, feature = "full-tests"))]
#[test]
#[cfg(unix)]
fn vad_runtime_ready_reports_loader_failure_as_blocker() {
    let mut context = fixture();
    let stub = context.install_bin_dir.join("vad-loader-stub");
    fs::create_dir_all(stub.parent().unwrap()).unwrap();
    executable(
        &stub,
        "#!/bin/sh\necho 'error while loading shared libraries: libonnxruntime.so.1: cannot open shared object file' >&2\nexit 127\n",
    );
    inject_vad_probe(&mut context, stub, Duration::from_secs(2));
    let row = result("vad_runtime_ready", &context);
    assert_eq!(row.status, Status::Fail);
    assert_eq!(row.severity, Severity::Blocker);
    assert!(row.detail.contains("libonnxruntime.so.1"), "{}", row.detail);
}

#[cfg(all(test, feature = "full-tests"))]
#[test]
#[cfg(unix)]
fn vad_runtime_ready_accepts_closed_stdin_usage_contract() {
    let mut context = fixture();
    let stub = context.install_bin_dir.join("vad-healthy-stub");
    fs::create_dir_all(stub.parent().unwrap()).unwrap();
    executable(
        &stub,
        "#!/bin/sh\nprintf '%s\\n' '{\"schema\":\"solstone-vad-error-v1\",\"reason\":\"malformed-request\",\"detail\":\"empty\"}'\nexit 64\n",
    );
    inject_vad_probe(&mut context, stub, Duration::from_secs(2));
    let row = result("vad_runtime_ready", &context);
    assert_eq!(row.status, Status::Ok);
    assert_eq!(row.severity, Severity::Blocker);
}

#[test]
fn stall_warn_omits_duplicate_and_queue_clauses() {
    let context = fixture();
    let now = context.now.as_millisecond();
    write_client_fixture(
        &context,
        "abcdefgh",
        serde_json::json!({
            "key":"abcdefgh-key", "name":"phone", "enabled":true, "created_at":1,
            "last_seen": now - 1_000,
            "last_segment_received_at": now - 86_400_001,
            "stats": {"duplicates_rejected": 793866},
            "health": {"beacon": {"pending_queue_depth": 4}, "ingest_rejection":{"active_count":1}}
        }),
    );
    let row = result("client_delivery_stall", &context);
    assert_eq!(row.status, Status::Warn);
    assert!(!row.detail.contains("duplicate"));
    assert!(!row.detail.contains("pending queue"));
}

fn write_rejected_fleet(context: &CheckContext, name: impl Fn(usize) -> String, seen_age: i64) {
    let now = context.now.as_millisecond();
    for (index, prefix) in ["abcdefgh", "ijklmnop", "qrstuvwx", "yzabcdef"]
        .into_iter()
        .enumerate()
    {
        write_client_fixture(
            context,
            prefix,
            serde_json::json!({
                "key": format!("{prefix}-key"), "name": name(index), "enabled": true,
                "created_at": 1, "last_seen": now-seen_age,
                "last_segment_received_at": now-41*3_600_000,
                "health": {"ingest_rejection": {"active_count": 1}}
            }),
        );
    }
    write_client_fixture(
        context,
        "residu01",
        serde_json::json!({
            "key": "residu01-key",
            "name": "unseen-residue",
            "enabled": true,
            "created_at": 1,
            "last_seen": now - 1,
        }),
    );
}

fn assert_facts_survive_in_json_and_not_text(capture: &CheckResult, stall: &CheckResult) {
    assert_eq!(capture.client_delivery, stall.client_delivery);
    let facts = capture.client_delivery.as_ref().expect("facts");
    assert_eq!(facts.assessed.len(), 4);
    assert_eq!(facts.unassessed.len(), 1);
    assert_eq!(facts.unassessed[0].name, "unseen-residue");
    assert!(!stall.detail.contains("unseen-residue"));
    let serialized = serde_json::to_value(facts).unwrap();
    for row in &facts.assessed {
        assert!(serialized.to_string().contains(&row.name));
    }
    let mut bytes = Vec::new();
    output::emit_jsonl_to(
        &mut bytes,
        std::slice::from_ref(stall),
        "2026-01-01T00:00:00Z",
        1,
        5015,
    );
    let jsonl = String::from_utf8(bytes).unwrap();
    assert!(jsonl.contains("unseen-residue"));
    for row in &facts.assessed {
        assert!(jsonl.contains(&row.name));
    }
    assert!(jsonl.contains("client_delivery"));
    assert!(
        serde_json::to_value(stall)
            .unwrap()
            .get("client_delivery")
            .is_some()
    );
    let mut text = Vec::new();
    output::emit_text_to(&mut text, std::slice::from_ref(stall), false).unwrap();
    let text = String::from_utf8(text).unwrap();
    assert!(!text.contains("unseen-residue"), "{text}");
    for token in [
        "awaiting_first_delivery",
        "invalid_delivery_evidence",
        "registration_residue",
        "registry_unknown",
        "partial_registry",
        "registry_empty",
        "no_eligible_records",
        "registry_complete",
    ] {
        assert!(!text.contains(token), "{token} leaked into text: {text}");
    }
}

#[test]
fn delivery_facts_survive_truncated_detail_and_are_absent_from_text() {
    let context = fixture();
    write_rejected_fleet(&context, |index| format!("d{index}"), 200_000);
    let capture = result("capture_health", &context);
    let stall = result("client_delivery_stall", &context);
    assert_eq!(capture.status, Status::Warn);
    assert_eq!(stall.status, Status::Warn);
    assert!(
        capture.detail.contains("+1 more"),
        "join_capped must fire: {}",
        capture.detail
    );
    assert!(
        stall.detail.contains("+1 more"),
        "join_capped must fire: {}",
        stall.detail
    );
    assert_facts_survive_in_json_and_not_text(&capture, &stall);
}

#[test]
fn delivery_facts_survive_400_truncation_with_rejections() {
    let context = fixture();
    let long = "x".repeat(160);
    write_rejected_fleet(&context, |index| format!("{long}{index}"), 200_000);
    let capture = result("capture_health", &context);
    let stall = result("client_delivery_stall", &context);
    assert_eq!(capture.status, Status::Warn);
    assert_eq!(stall.status, Status::Warn);
    assert!(
        stall.detail.ends_with("...") && stall.detail.len() == 400,
        "truncate must fire: len={} detail={}",
        stall.detail.len(),
        stall.detail
    );
    assert!(
        capture.detail.ends_with("...") && capture.detail.len() == 400,
        "truncate must fire: len={} detail={}",
        capture.detail.len(),
        capture.detail
    );
    assert_facts_survive_in_json_and_not_text(&capture, &stall);
}

#[test]
fn quiet_devices_preserve_reach_facts_without_inventing_failure() {
    let hour = 3_600_000;
    let running = fixture();
    let now = running.now.as_millisecond();
    write_device(
        &running,
        "abcdefgh",
        "phone",
        now - 1_000,
        Some(now - 89 * hour),
    );
    let stale = fixture();
    let now = stale.now.as_millisecond();
    write_device(
        &stale,
        "abcdefgh",
        "phone",
        now - 60_000,
        Some(now - 89 * hour),
    );
    let asleep = fixture();
    let now = asleep.now.as_millisecond();
    write_device(
        &asleep,
        "abcdefgh",
        "phone",
        now - 200_000,
        Some(now - 89 * hour),
    );

    let running_capture = result("capture_health", &running);
    let running_stall = result("client_delivery_stall", &running);
    let stale_capture = result("capture_health", &stale);
    let stale_stall = result("client_delivery_stall", &stale);
    let asleep_capture = result("capture_health", &asleep);
    let asleep_stall = result("client_delivery_stall", &asleep);

    for row in [
        &running_capture,
        &running_stall,
        &stale_capture,
        &stale_stall,
        &asleep_capture,
        &asleep_stall,
    ] {
        assert_eq!(row.status, Status::Ok);
        assert!(row.fix.is_none());
        assert!(!row.detail.contains("isn't adding"));
        assert!(!row.detail.contains("still running"));
    }
    assert_eq!(
        running_capture.client_delivery,
        running_stall.client_delivery
    );
    assert_eq!(stale_capture.client_delivery, stale_stall.client_delivery);
    assert_eq!(asleep_capture.client_delivery, asleep_stall.client_delivery);
    let running_facts = serde_json::to_value(&running_capture.client_delivery).unwrap();
    let stale_facts = serde_json::to_value(&stale_capture.client_delivery).unwrap();
    let asleep_facts = serde_json::to_value(&asleep_capture.client_delivery).unwrap();
    assert_eq!(running_facts["assessed"][0]["reach"], "active");
    assert_eq!(stale_facts["assessed"][0]["reach"], "stale");
    assert_eq!(asleep_facts["assessed"][0]["reach"], "offline");
    let strip_reach = |value: &serde_json::Value| {
        let mut stripped = value.clone();
        for key in ["assessed", "unassessed"] {
            if let Some(rows) = stripped[key].as_array_mut() {
                for row in rows {
                    row.as_object_mut().unwrap().remove("reach");
                }
            }
        }
        stripped
    };
    assert_eq!(strip_reach(&running_facts), strip_reach(&stale_facts));
    assert_eq!(strip_reach(&running_facts), strip_reach(&asleep_facts));
}

fn rfc3339_millis(timestamp: i64) -> String {
    solstone_core_time::utc_rfc3339(
        jiff::Timestamp::from_millisecond(timestamp).expect("fixture timestamp"),
    )
}

#[test]
fn quiet_single_source_capture_and_stall_are_informational() {
    let hour = 3_600_000;
    let expected_capture =
        "rollup=quiet; no rejected uploads recorded; see devices for last delivery times";
    let expected_stall = "no rejected uploads recorded; see devices for last delivery times";
    for sources in [
        None,
        Some(serde_json::json!({
            "audio": {"last_accepted_ingest_at": ""}
        })),
        Some(serde_json::json!({
            "": {"last_accepted_ingest_at": ""}
        })),
    ] {
        let c = fixture();
        let now = c.now.as_millisecond();
        let last_sent = now - 89 * hour;
        let stamp = rfc3339_millis(last_sent);
        let mut value = serde_json::json!({
            "key": "abcdefgh-key",
            "name": "phone",
            "enabled": true,
            "created_at": 1,
            "last_seen": now - 1_000,
            "last_segment_received_at": last_sent,
        });
        if let Some(mut sources) = sources {
            if let Some(audio) = sources.get_mut("audio") {
                audio["last_accepted_ingest_at"] = stamp.clone().into();
            }
            if let Some(default) = sources.get_mut("") {
                default["last_accepted_ingest_at"] = stamp.clone().into();
            }
            value["sources"] = sources;
        }
        write_client_fixture(&c, "abcdefgh", value);
        let capture = result("capture_health", &c);
        let stall = result("client_delivery_stall", &c);
        assert_eq!(capture.detail, expected_capture);
        assert_eq!(stall.detail, expected_stall);
        assert!(!capture.detail.contains("audio"));
        assert!(!stall.detail.contains("audio"));
        assert!(!capture.detail.contains("default"));
        assert!(!stall.detail.contains("default"));
    }
}

#[test]
fn multi_source_needs_attention_names_the_rejected_source() {
    let c = fixture();
    let now = c.now.as_millisecond();
    write_client_fixture(
        &c,
        "abcdefgh",
        serde_json::json!({
            "key": "abcdefgh-key",
            "name": "phone",
            "enabled": true,
            "created_at": 1,
            "last_seen": now - 1_000,
            "last_segment_received_at": now - 1_000,
            "sources": {
                "audio": {"last_accepted_ingest_at": rfc3339_millis(now - 1_000)},
                "location": {"last_accepted_ingest_at": rfc3339_millis(now - 700_000), "ingest_rejection": {"active_count": 1, "reason_code":"ingest_rejected", "first":rfc3339_millis(now), "latest":rfc3339_millis(now)}},
            }
        }),
    );
    let capture = result("capture_health", &c);
    let stall = result("client_delivery_stall", &c);
    assert_eq!(capture.status, Status::Warn);
    assert_eq!(stall.status, Status::Warn);
    assert_eq!(
        capture.detail,
        "rollup=attention; the solstone app on phone is having trouble adding location"
    );
    assert_eq!(
        stall.detail,
        "the journal rejected an upload from phone (location needs attention)"
    );
}

#[test]
fn multi_source_plural_need_attention_joins_rejected_names() {
    let c = fixture();
    let now = c.now.as_millisecond();
    let quiet = rfc3339_millis(now - 700_000);
    write_client_fixture(
        &c,
        "abcdefgh",
        serde_json::json!({
            "key": "abcdefgh-key",
            "name": "phone",
            "enabled": true,
            "created_at": 1,
            "last_seen": now - 1_000,
            "last_segment_received_at": now - 700_000,
            "sources": {
                "audio": {"last_accepted_ingest_at": quiet, "ingest_rejection": {"active_count": 1, "reason_code":"ingest_rejected", "first":rfc3339_millis(now), "latest":rfc3339_millis(now)}},
                "location": {"last_accepted_ingest_at": quiet, "ingest_rejection": {"active_count": 1, "reason_code":"ingest_rejected", "first":rfc3339_millis(now), "latest":rfc3339_millis(now)}},
                "screen": {"last_accepted_ingest_at": quiet, "ingest_rejection": {"active_count": 1, "reason_code":"ingest_rejected", "first":rfc3339_millis(now), "latest":rfc3339_millis(now)}},
            }
        }),
    );
    let capture = result("capture_health", &c);
    let stall = result("client_delivery_stall", &c);
    assert_eq!(capture.status, Status::Warn);
    assert_eq!(stall.status, Status::Warn);
    assert!(
        capture
            .detail
            .contains("having trouble adding audio, location, screen"),
        "capture should name the rejected sources: {}",
        capture.detail
    );
    assert!(
        stall
            .detail
            .contains("audio, location, screen need attention"),
        "stall should join rejected sources with the plural verb: {}",
        stall.detail
    );
    assert!(!capture.detail.contains("needs attention"));
    assert!(!stall.detail.contains("needs attention"));
}

#[test]
fn empty_source_is_named_default_on_a_multi_source_device() {
    let c = fixture();
    let now = c.now.as_millisecond();
    write_client_fixture(
        &c,
        "abcdefgh",
        serde_json::json!({
            "key": "abcdefgh-key",
            "name": "phone",
            "enabled": true,
            "created_at": 1,
            "last_seen": now - 1_000,
            "last_segment_received_at": now - 1_000,
            "sources": {
                "audio": {"last_accepted_ingest_at": rfc3339_millis(now - 1_000)},
                "": {"last_accepted_ingest_at": rfc3339_millis(now - 700_000), "ingest_rejection": {"active_count": 1, "reason_code":"ingest_rejected", "first":rfc3339_millis(now), "latest":rfc3339_millis(now)}},
            }
        }),
    );
    let capture = result("capture_health", &c);
    let stall = result("client_delivery_stall", &c);
    assert_eq!(capture.status, Status::Warn);
    assert_eq!(stall.status, Status::Warn);
    assert_eq!(
        capture.detail,
        "rollup=attention; the solstone app on phone is having trouble adding default"
    );
    assert_eq!(
        stall.detail,
        "the journal rejected an upload from phone (default needs attention)"
    );
}

#[test]
fn per_source_rejection_surfaces_in_client_ingest_health_capture_health_and_stall_after_sibling_upload()
 {
    let c = fixture();
    let now = c.now.as_millisecond();
    // Sibling source "audio" succeeded most recently (clearing top-level ingest_rejection to null),
    // while source "obsidian" still holds an active per-source rejection.
    write_client_fixture(
        &c,
        "abcdefgh",
        serde_json::json!({
            "key": "abcdefgh-key",
            "name": "phone",
            "enabled": true,
            "created_at": 1,
            "last_seen": now - 1_000,
            "last_segment_received_at": now - 1_000,
            "sources": {
                "audio": {"last_accepted_ingest_at": rfc3339_millis(now - 1_000)},
                "obsidian": {
                    "ingest_rejection": {
                        "active_count": 3,
                        "reason_code": "obsidian_invalid",
                        "first": rfc3339_millis(now),
                        "latest": rfc3339_millis(now),
                    }
                },
            }
        }),
    );

    let ingest = result("client_ingest_health", &c);
    let capture = result("capture_health", &c);
    let stall = result("client_delivery_stall", &c);
    assert_eq!(ingest.status, Status::Warn);
    assert_eq!(
        ingest.detail,
        "device phone failing ingest: obsidian_invalid, 3x since 2026-01-01"
    );
    assert_eq!(capture.status, Status::Warn);
    assert_eq!(
        capture.detail,
        "rollup=attention; the solstone app on phone is having trouble adding obsidian"
    );
    assert_eq!(stall.status, Status::Warn);
    assert_eq!(
        stall.detail,
        "the journal rejected an upload from phone (obsidian needs attention)"
    );

    // When top-level ingest_rejection still holds the identical rejection, client_ingest_health deduplicates it.
    let same_ts = rfc3339_millis(now);
    std::fs::write(
        c.journal_path.join("link/devices.json"),
        serde_json::json!({
            "abcdefgh": {
                "last_seen_at": rfc3339_millis(now - 1_000),
                "ingest_rejection": {
                    "active_count": 3,
                    "reason_code": "obsidian_invalid",
                    "first": same_ts,
                    "latest": same_ts,
                },
                "sources": {
                    "obsidian": {
                        "ingest_rejection": {
                            "active_count": 3,
                            "reason_code": "obsidian_invalid",
                            "first": same_ts,
                            "latest": same_ts,
                        }
                    }
                }
            }
        })
        .to_string(),
    )
    .unwrap();
    let deduped = result("client_ingest_health", &c);
    assert_eq!(deduped.status, Status::Warn);
    assert_eq!(
        deduped.detail,
        "device phone failing ingest: obsidian_invalid, 3x since 2026-01-01"
    );
}

#[test]
fn batteries_preserve_staged_home_and_journal() {
    let c = fixture();
    fs::create_dir_all(&c.home_dir).unwrap();
    fs::write(c.home_dir.join("marker"), "home").unwrap();
    let journal_before = snapshot(&c.journal_path);
    let home_before = snapshot(&c.home_dir);
    let _ = run(&args(), &c);
    assert_eq!(snapshot(&c.journal_path), journal_before);
    assert_eq!(snapshot(&c.home_dir), home_before);
    let _ = run(
        &DoctorArgs {
            readiness: true,
            ..args()
        },
        &c,
    );
    assert_eq!(snapshot(&c.journal_path), journal_before);
    assert_eq!(snapshot(&c.home_dir), home_before);
    assert!(!c.journal_path.join("chronicle").exists());
    assert!(!c.journal_path.join("apps/observer/observers").exists());
}

#[test]
fn unretryable_transcribe_input_reports_healthy_zero_on_clean_journal() {
    let c = fixture();
    let scan_result = crate::checks::unretryable_transcribe_input::scan(&c.journal_path);
    assert_eq!(
        scan_result,
        crate::checks::unretryable_transcribe_input::UnretryableScan::Counted(
            std::collections::BTreeSet::new()
        )
    );

    let row = result("unretryable_transcribe_input", &c);
    assert_eq!(row.status, Status::Ok);
    assert_eq!(
        row.detail,
        "0 recordings the journal will not retry on its own (handler: transcribe, reason_code: corrupt_input)"
    );
    assert_eq!(row.fix, None);
}

#[test]
fn unretryable_transcribe_input_reports_warn_without_retry_on_corrupt_input() {
    let c = fixture();
    let segment_dir = c.journal_path.join("chronicle/20260101/120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    let audio_jsonl = segment_dir.join("audio.jsonl");
    fs::write(
        audio_jsonl,
        "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n",
    )
    .unwrap();

    let scan_result = crate::checks::unretryable_transcribe_input::scan(&c.journal_path);
    let mut expected_set = std::collections::BTreeSet::new();
    expected_set.insert((
        "20260101".to_owned(),
        "_default".to_owned(),
        "120000_60".to_owned(),
    ));
    assert_eq!(
        scan_result,
        crate::checks::unretryable_transcribe_input::UnretryableScan::Counted(expected_set)
    );

    let row = result("unretryable_transcribe_input", &c);
    assert_eq!(row.status, Status::Warn);
    assert_eq!(
        row.detail,
        "1 recordings the journal will not retry on its own (handler: transcribe, reason_code: corrupt_input): 20260101/_default/120000_60"
    );
    assert!(row.fix.is_none());
}

#[test]
fn unretryable_transcribe_input_reads_arbitrary_speech_names_and_ignores_other_jsonl() {
    let c = fixture();
    let segment = c.journal_path.join("chronicle/20260101/120000_60");
    fs::create_dir_all(&segment).unwrap();
    fs::write(segment.join("note-0.jsonl"), "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n").unwrap();
    fs::write(segment.join("events.jsonl"), "not a transcript\n").unwrap();
    let row = result("unretryable_transcribe_input", &c);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.starts_with("1 recordings"));
    assert!(row.fix.is_none());
    fs::write(segment.join("note-0.jsonl"), "{\"_solstone_processing\":{\"handler\":\"describe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n").unwrap();
    assert_eq!(
        result("unretryable_transcribe_input", &c).status,
        Status::Ok
    );
}

#[test]
fn unretryable_transcribe_input_formats_direct_and_named_streams_and_truncates() {
    let c = fixture();
    for i in 0..15 {
        let day = format!("202601{:02}", i + 1);
        let segment_dir = c
            .journal_path
            .join(format!("chronicle/{day}/stream_long_name_{i}/120000_60"));
        fs::create_dir_all(&segment_dir).unwrap();
        fs::write(
            segment_dir.join("audio.jsonl"),
            "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n",
        )
        .unwrap();
    }

    let scan_result = crate::checks::unretryable_transcribe_input::scan(&c.journal_path);
    match scan_result {
        crate::checks::unretryable_transcribe_input::UnretryableScan::Counted(set) => {
            assert_eq!(set.len(), 15);
        }
        other => panic!("expected Counted, got {other:?}"),
    }

    let row = result("unretryable_transcribe_input", &c);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.len() <= 400);
    assert!(row.detail.ends_with("..."));
    assert!(row.detail.starts_with(
        "15 recordings the journal will not retry on its own (handler: transcribe, reason_code: corrupt_input): "
    ));
}

#[test]
fn unretryable_transcribe_input_corrupt_input_on_completed_fold_day_is_healthy_to_caught_up_and_warn_to_unretryable()
 {
    let c = fixture();
    configure_daily_work(&c.journal_path, None);
    incomplete(&c, "20260101");

    let segment_dir = c.journal_path.join("chronicle/20260101/120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    fs::write(
        segment_dir.join("audio.jsonl"),
        "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n",
    )
    .unwrap();

    health(
        &c,
        "20260101",
        &[
            "{\"event\":\"sense.complete\",\"ts\":1,\"mode\":\"segment\",\"stream\":\"_default\",\"segment\":\"120000_60\",\"density\":\"active\"}",
            "{\"event\":\"talent.complete\",\"ts\":2,\"mode\":\"segment\",\"stream\":\"_default\",\"segment\":\"120000_60\",\"name\":\"documents\"}",
        ],
    );

    let caught_up_row = result("journal_caught_up", &c);
    assert_eq!(caught_up_row.status, Status::Warn);

    let unretryable_row = result("unretryable_transcribe_input", &c);
    assert_eq!(unretryable_row.status, Status::Warn);
}

#[test]
fn unretryable_transcribe_input_ac4_without_sense_complete_trips_caught_up() {
    let c = fixture();
    configure_daily_work(&c.journal_path, None);
    incomplete(&c, "20260101");

    let segment_dir = c.journal_path.join("chronicle/20260101/120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    fs::write(
        segment_dir.join("audio.jsonl"),
        "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n",
    )
    .unwrap();

    health(
        &c,
        "20260101",
        &[
            "{\"event\":\"talent.complete\",\"ts\":2,\"mode\":\"segment\",\"stream\":\"_default\",\"segment\":\"120000_60\",\"name\":\"documents\"}",
        ],
    );

    let caught_up_row = result("journal_caught_up", &c);
    assert_eq!(caught_up_row.status, Status::Warn);
}

#[test]
fn unretryable_transcribe_input_ac4_with_unrelated_pending_trips_caught_up() {
    let c = fixture();
    configure_daily_work(&c.journal_path, None);
    incomplete(&c, "20260101");

    let segment_dir = c.journal_path.join("chronicle/20260101/120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    fs::write(
        segment_dir.join("audio.jsonl"),
        "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n",
    )
    .unwrap();

    health(
        &c,
        "20260101",
        &[
            "{\"event\":\"sense.complete\",\"ts\":1,\"mode\":\"segment\",\"stream\":\"_default\",\"segment\":\"120000_60\",\"density\":\"active\"}",
            "{\"event\":\"talent.complete\",\"ts\":2,\"mode\":\"segment\",\"stream\":\"_default\",\"segment\":\"120000_60\",\"name\":\"documents\"}",
        ],
    );

    let aged = SystemTime::UNIX_EPOCH
        + Duration::from_millis((c.now.as_millisecond() - (MODALITY_INPUT_AGED_MS + 1_000)) as u64);
    stage_raw_audio_pending(&c, aged);

    let caught_up_row = result("journal_caught_up", &c);
    assert_eq!(caught_up_row.status, Status::Warn);

    let unretryable_row = result("unretryable_transcribe_input", &c);
    assert_eq!(unretryable_row.status, Status::Warn);
}

#[test]
fn unretryable_transcribe_input_negative_twin_exhausted_decode_transient_is_zero() {
    let c = fixture();
    let segment_dir = c.journal_path.join("chronicle/20260101/120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    let audio_jsonl = segment_dir.join("audio.jsonl");
    let record = serde_json::json!({
        "handler": solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
        "state": solstone_core_processing_record::vocab::STATE_FAILED,
        "reason_code": solstone_core_processing_record::vocab::REASON_DECODE_TRANSIENT,
        "attempts": 3,
    });
    fs::write(
        &audio_jsonl,
        format!("{{\"_solstone_processing\":{}}}\n", record),
    )
    .unwrap();

    let state = solstone_core_system_health::derive_modality_state(
        &segment_dir,
        "audio",
        false,
        true,
        false,
        Some(&record),
        c.now,
    );
    assert_eq!(state, solstone_core_system_health::DataState::FailedFinal);

    let scan_result = crate::checks::unretryable_transcribe_input::scan(&c.journal_path);
    assert_eq!(
        scan_result,
        crate::checks::unretryable_transcribe_input::UnretryableScan::Counted(
            std::collections::BTreeSet::new()
        )
    );

    let row = result("unretryable_transcribe_input", &c);
    assert_eq!(row.status, Status::Ok);
}

#[test]
fn unretryable_transcribe_input_negative_twin_describe_corrupt_input_is_zero() {
    let c = fixture();
    let segment_dir = c.journal_path.join("chronicle/20260101/120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    fs::write(
        segment_dir.join("screen.jsonl"),
        "{\"_solstone_processing\":{\"handler\":\"describe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n",
    )
    .unwrap();

    let scan_result = crate::checks::unretryable_transcribe_input::scan(&c.journal_path);
    assert_eq!(
        scan_result,
        crate::checks::unretryable_transcribe_input::UnretryableScan::Counted(
            std::collections::BTreeSet::new()
        )
    );

    let row = result("unretryable_transcribe_input", &c);
    assert_eq!(row.status, Status::Ok);
}

#[test]
fn unretryable_transcribe_input_negative_twin_no_audio_stream_is_zero() {
    let c = fixture();
    let segment_dir = c.journal_path.join("chronicle/20260101/120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    let record = serde_json::json!({
        "handler": solstone_core_processing_record::vocab::HANDLER_TRANSCRIBE,
        "state": solstone_core_processing_record::vocab::STATE_FAILED,
        "reason_code": solstone_core_processing_record::vocab::REASON_NO_AUDIO_STREAM,
        "attempts": 1,
    });
    fs::write(
        segment_dir.join("audio.jsonl"),
        format!("{{\"_solstone_processing\":{}}}\n", record),
    )
    .unwrap();

    let state = solstone_core_system_health::derive_modality_state(
        &segment_dir,
        "audio",
        false,
        true,
        false,
        Some(&record),
        c.now,
    );
    assert_eq!(state, solstone_core_system_health::DataState::FailedFinal);

    let scan_result = crate::checks::unretryable_transcribe_input::scan(&c.journal_path);
    assert_eq!(
        scan_result,
        crate::checks::unretryable_transcribe_input::UnretryableScan::Counted(
            std::collections::BTreeSet::new()
        )
    );

    let row = result("unretryable_transcribe_input", &c);
    assert_eq!(row.status, Status::Ok);
}

#[test]
fn unretryable_transcribe_input_cannot_determine_on_missing_handler_field() {
    let c = fixture();
    let segment_dir = c.journal_path.join("chronicle/20260101/120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    fs::write(
        segment_dir.join("audio.jsonl"),
        "{\"_solstone_processing\":{\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n",
    )
    .unwrap();

    let scan_result = crate::checks::unretryable_transcribe_input::scan(&c.journal_path);
    assert!(matches!(
        scan_result,
        crate::checks::unretryable_transcribe_input::UnretryableScan::CannotDetermine(_)
    ));

    let row = result("unretryable_transcribe_input", &c);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.starts_with(
        "could not determine how many recordings the journal will not retry on its own ("
    ));
}

#[test]
fn unretryable_transcribe_input_cannot_determine_on_oversized_first_row() {
    let c = fixture();
    let segment_dir = c.journal_path.join("chronicle/20260101/120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    let oversized = "a".repeat(70_000) + "\n";
    fs::write(segment_dir.join("audio.jsonl"), oversized).unwrap();

    let scan_result = crate::checks::unretryable_transcribe_input::scan(&c.journal_path);
    assert!(matches!(
        scan_result,
        crate::checks::unretryable_transcribe_input::UnretryableScan::CannotDetermine(_)
    ));

    let row = result("unretryable_transcribe_input", &c);
    assert_eq!(row.status, Status::Warn);
}

#[test]
fn unretryable_transcribe_input_scans_across_days_outside_backlog_window_and_multiple_streams() {
    let c = fixture();
    // Create 32 days: 20250101 through 20250201
    for i in 1..=31 {
        let day_dir = c.journal_path.join(format!("chronicle/202501{:02}", i));
        fs::create_dir_all(&day_dir).unwrap();
    }
    let day_dir = c.journal_path.join("chronicle/20250201");
    fs::create_dir_all(&day_dir).unwrap();

    // In the oldest day 20250101 (outside the 30-day window):
    // Two named streams with corrupt_input
    let phone_dir = c.journal_path.join("chronicle/20250101/phone/120000_60");
    fs::create_dir_all(&phone_dir).unwrap();
    fs::write(
        phone_dir.join("audio.jsonl"),
        "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n",
    )
    .unwrap();

    let watch_dir = c.journal_path.join("chronicle/20250101/watch/120000_60");
    fs::create_dir_all(&watch_dir).unwrap();
    fs::write(
        watch_dir.join("audio.jsonl"),
        "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n",
    )
    .unwrap();

    // Control: tablet stream with decode_transient attempts:1
    let tablet_dir = c.journal_path.join("chronicle/20250101/tablet/120000_60");
    fs::create_dir_all(&tablet_dir).unwrap();
    fs::write(
        tablet_dir.join("audio.jsonl"),
        "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"reason_code\":\"decode_transient\",\"attempts\":1}}\n",
    )
    .unwrap();

    let scan_result = crate::checks::unretryable_transcribe_input::scan(&c.journal_path);
    let mut expected_set = std::collections::BTreeSet::new();
    expected_set.insert((
        "20250101".to_owned(),
        "phone".to_owned(),
        "120000_60".to_owned(),
    ));
    expected_set.insert((
        "20250101".to_owned(),
        "watch".to_owned(),
        "120000_60".to_owned(),
    ));

    assert_eq!(
        scan_result,
        crate::checks::unretryable_transcribe_input::UnretryableScan::Counted(expected_set)
    );

    let row = result("unretryable_transcribe_input", &c);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.starts_with(
        "2 recordings the journal will not retry on its own (handler: transcribe, reason_code: corrupt_input): "
    ));
    assert!(row.detail.contains("20250101/phone/120000_60"));
    assert!(row.detail.contains("20250101/watch/120000_60"));
    assert!(!row.detail.contains("tablet"));
}

#[test]
#[cfg(unix)]
fn unretryable_transcribe_input_cannot_determine_on_unreadable_directory() {
    use std::os::unix::fs::PermissionsExt;

    struct RestorePerms(PathBuf);
    impl Drop for RestorePerms {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
        }
    }

    let c = fixture();
    let day_dir = c.journal_path.join("chronicle/20260101");
    let segment_dir = day_dir.join("120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    fs::write(
        segment_dir.join("audio.jsonl"),
        "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n",
    )
    .unwrap();

    let _guard = RestorePerms(day_dir.clone());
    fs::set_permissions(&day_dir, fs::Permissions::from_mode(0o000)).unwrap();

    let scan_result = crate::checks::unretryable_transcribe_input::scan(&c.journal_path);
    assert!(
        matches!(
            scan_result,
            crate::checks::unretryable_transcribe_input::UnretryableScan::CannotDetermine(_)
        ),
        "expected CannotDetermine on unreadable day dir, got {:?}",
        scan_result
    );

    let row = result("unretryable_transcribe_input", &c);
    assert_eq!(row.status, Status::Warn);
}

#[test]
fn unretryable_transcribe_input_registered_for_both_platforms() {
    let entry = registry::lookup(Battery::Journal, "unretryable_transcribe_input")
        .expect("unretryable_transcribe_input must be registered in Journal battery");
    assert!(entry.check.platforms.contains(&Platform::Linux));
    assert!(entry.check.platforms.contains(&Platform::Darwin));
}

#[test]
fn unretryable_transcribe_input_ac4_fixture_reports_backlog_view_complete() {
    let c = fixture();
    configure_daily_work(&c.journal_path, None);
    incomplete(&c, "20260101");

    let segment_dir = c.journal_path.join("chronicle/20260101/120000_60");
    fs::create_dir_all(&segment_dir).unwrap();
    fs::write(
        segment_dir.join("audio.jsonl"),
        "{\"_solstone_processing\":{\"handler\":\"transcribe\",\"state\":\"failed\",\"reason_code\":\"corrupt_input\"}}\n",
    )
    .unwrap();

    health(
        &c,
        "20260101",
        &[
            "{\"event\":\"sense.complete\",\"ts\":1,\"mode\":\"segment\",\"stream\":\"_default\",\"segment\":\"120000_60\",\"density\":\"active\"}",
            "{\"event\":\"talent.complete\",\"ts\":2,\"mode\":\"segment\",\"stream\":\"_default\",\"segment\":\"120000_60\",\"name\":\"documents\"}",
        ],
    );

    let source = solstone_core_system_health::FilesystemHealthLogSource::new(&c.journal_path);
    let segment_source = solstone_core_system_health::FilesystemSegmentSource;
    let view = solstone_core_system_health::read_backlog_view(
        &source,
        &segment_source,
        &c.journal_path,
        solstone_core_system_health::BACKLOG_DEFAULT_WINDOW,
        c.now,
    )
    .unwrap();
    let day = view
        .days
        .iter()
        .find(|d| d.day == "20260101")
        .expect("20260101 backlog day exists");
    assert_eq!(
        day.state,
        solstone_core_system_health::BACKLOG_STATE_COMPLETE
    );
    // `day.segments` in `BacklogDay` is `segment_depth` (not_sensed + completion.not_thought), which is 0 for a complete day.
    assert_eq!(day.segments, 0);
    assert_eq!(view.pending_days, 0);
    assert_eq!(view.stuck_days, 0);
}

/// ⛔ Stale statistics are a Warn, not a Skip.
///
/// `output::render` shows only Fail and Warn without `--verbose`, so a Skip
/// here is invisible on a plain `journal doctor` -- and this is the one
/// cannot-tell that means the check has quietly stopped protecting the owner,
/// which is the failure class it exists to catch. `journal_caught_up` routes
/// its own cannot-tell the same way.
#[test]
fn stale_statistics_reach_the_owner_instead_of_being_skipped() {
    let context = fixture();
    fs::create_dir_all(&context.journal_path).unwrap();
    let generated = context.now - jiff::SignedDuration::from_hours(48);
    fs::write(
        context.journal_path.join("stats.json"),
        serde_json::to_vec(&serde_json::json!({
            "generated_at": solstone_core_time::utc_rfc3339(generated),
            "evidence_unreadable_days": [],
            "segment_fold_failed_days": [],
        }))
        .unwrap(),
    )
    .unwrap();

    let result = crate::checks::journal_sources_readable::run(
        &context,
        registry::lookup(Battery::Journal, "journal_sources_readable")
            .unwrap()
            .check,
    )
    .unwrap();

    assert_eq!(result.status, Status::Warn);
    assert!(
        result.fix.is_some(),
        "a cannot-tell the owner can see needs something to do about it"
    );
}

/// ⚠ The fix line may only say "the file named above" when a file was actually
/// named. The fold-failed branch never names one, so an unconditional fix line
/// points the owner at something they cannot see.
#[test]
fn the_fix_line_names_a_file_only_when_one_was_named() {
    let context = fixture();
    fs::create_dir_all(&context.journal_path).unwrap();
    fs::write(
        context.journal_path.join("stats.json"),
        serde_json::to_vec(&serde_json::json!({
            "generated_at": solstone_core_time::utc_rfc3339(context.now),
            "evidence_unreadable_days": [],
            "segment_fold_failed_days": ["20251231"],
        }))
        .unwrap(),
    )
    .unwrap();

    let result = crate::checks::journal_sources_readable::run(
        &context,
        registry::lookup(Battery::Journal, "journal_sources_readable")
            .unwrap()
            .check,
    )
    .unwrap();

    assert_eq!(result.status, Status::Warn);
    assert!(
        !result
            .fix
            .as_deref()
            .unwrap_or_default()
            .contains("named above"),
        "no file was named in {:?}, so the fix must not point at one: {:?}",
        result.detail,
        result.fix
    );
}

/// ⛔ Age is judged BEFORE the field-presence skip.
///
/// A document that both predates the field and is weeks old hit the predate
/// arm first, returned Skip, and rendered nothing on a plain `journal doctor`
/// -- the silent clean this check was added to close, reappearing through the
/// arm ordering.
#[test]
fn a_document_that_is_both_stale_and_pre_field_still_reaches_the_owner() {
    let context = fixture();
    fs::create_dir_all(&context.journal_path).unwrap();
    let generated = context.now - jiff::SignedDuration::from_hours(72);
    fs::write(
        context.journal_path.join("stats.json"),
        // ⚠ No `evidence_unreadable_days` key at all: this is the shape a
        // document written before the field existed has.
        serde_json::to_vec(
            &serde_json::json!({ "generated_at": solstone_core_time::utc_rfc3339(generated) }),
        )
        .unwrap(),
    )
    .unwrap();

    let result = crate::checks::journal_sources_readable::run(
        &context,
        registry::lookup(Battery::Journal, "journal_sources_readable")
            .unwrap()
            .check,
    )
    .unwrap();

    assert_eq!(
        result.status,
        Status::Warn,
        "a stale pre-field document must not render as a silent skip: {:?}",
        result.detail
    );
}

/// ⚠ The fix line may only say "the file named above" when the cause actually
/// names a path. A day key that is 8 digits but not a calendar date renders
/// "invalid day ...", which names no file.
#[test]
fn a_pathless_cause_does_not_promise_a_file() {
    let context = fixture();
    fs::create_dir_all(&context.journal_path).unwrap();
    fs::write(
        context.journal_path.join("stats.json"),
        serde_json::to_vec(&serde_json::json!({
            "generated_at": solstone_core_time::utc_rfc3339(context.now),
            "evidence_unreadable_days": [
                { "day": "20260230", "cause": "invalid day 20260230; expected YYYYMMDD calendar date" }
            ],
            "segment_fold_failed_days": [],
        }))
        .unwrap(),
    )
    .unwrap();

    let result = crate::checks::journal_sources_readable::run(
        &context,
        registry::lookup(Battery::Journal, "journal_sources_readable")
            .unwrap()
            .check,
    )
    .unwrap();

    assert_eq!(result.status, Status::Warn);
    let fix = result.fix.as_deref().unwrap_or_default();
    assert!(
        !fix.contains("the file named above"),
        "the cause names no file, so the fix must not point at one: {fix:?}"
    );
    // ⛔ And 20260230 is eight digits but not a calendar date, so
    // `journal reprocess 20260230` refuses with "expected day in YYYYMMDD
    // format" -- which reads as the owner's own typo, about a day this line
    // handed them.
    assert!(
        !fix.contains("reprocess"),
        "a day that cannot parse must not be sent to reprocess: {fix:?}"
    );
    // ⛔ And the day rides with the cause, so an owner who repairs one of
    // several days does not read the surviving warning as a failed repair.
    assert!(
        result.detail.contains("20260230:"),
        "the shown cause must carry its own day: {:?}",
        result.detail
    );
}

#[test]
fn journal_caught_up_surfaces_review_conflict_and_tailored_recommendations() {
    let c = fixture();
    let root = &c.journal_path;
    let day = "20251230";
    configure_daily_work(root, Some("entities:entities_review"));
    let seg_dir = root.join("chronicle").join(day).join("120000_60");
    fs::create_dir_all(seg_dir.join("talents")).unwrap();
    fs::write(seg_dir.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
    fs::create_dir_all(root.join("facets/work")).unwrap();
    fs::write(root.join("facets/work/facet.json"), r#"{"name":"work"}"#).unwrap();
    incomplete(&c, day);

    let coverage = solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
    let unit = coverage
        .units
        .iter()
        .find(|unit| unit.identity.name == "entities:entities_review")
        .unwrap();
    let mut record = solstone_core_journal_io::DailyUnitRecord::new(
        unit.identity.clone(),
        &unit.evidence_revision,
        &unit.contract_digest,
    );
    // 1. Retrying case (failure_count == 1, no started receipts)
    record.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
    record.reason_code = Some("daily_owner_conflict".into());
    record.owner_conflict_kind = Some("alias_claimed".into());
    record.failure_count = 1;
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();

    let row = result("journal_caught_up", &c);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.contains("20251230"));
    let fix = row.fix.as_deref().unwrap_or_default();
    assert_eq!(
        fix,
        "entities:entities_review stopped on 20251230/work with reason alias_claimed; it can retry on the next eligible run"
    );
    assert!(!fix.contains("conflict"), "{fix}");
    assert!(!fix.contains("journal health"), "{fix}");
    assert!(!fix.contains("prioritize"), "{fix}");

    // 2. Exhausted case (failure_count == 2, no started receipts)
    record.failure_count = 2;
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();

    let row = result("journal_caught_up", &c);
    assert_eq!(row.status, Status::Warn);
    let fix = row.fix.as_deref().unwrap_or_default();
    assert_eq!(
        fix,
        "entities:entities_review stopped on 20251230/work with reason alias_claimed after its automatic retry; run solstone journal reprocess 20251230 --unit entities:entities_review --facet work"
    );
    assert!(!fix.contains("conflict"), "{fix}");
    assert!(!fix.contains("journal health"), "{fix}");

    let facet = root.join("facets/work/facet.json");
    let before = fs::read(&facet).unwrap();
    let mut muted: serde_json::Value = serde_json::from_slice(&before).unwrap();
    muted["muted"] = true.into();
    fs::write(&facet, muted.to_string()).unwrap();
    let paused = result("journal_caught_up", &c);
    assert!(
        !paused
            .fix
            .unwrap_or_default()
            .contains("entities:entities_review")
    );
    fs::write(&facet, before).unwrap();

    // 3. Authentic crash: Unfinished, no reason_code, uncommitted started receipt
    record.status = solstone_core_journal_io::DailyUnitStatus::Unfinished;
    record.reason_code = None;
    record.owner_conflict_kind = None;
    record.receipts.push(serde_json::json!({
        "kind": "owner_action",
        "action_id": "0:test",
        "token": "tok",
        "state": "started"
    }));
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let row2 = result("journal_caught_up", &c);
    let fix2 = row2.fix.as_deref().unwrap_or_default();
    assert_eq!(
        fix2,
        "entities:entities_review may have started an entity review change but did not confirm completion on 20251230/work; resolve the in-progress change before reprocessing"
    );
    assert!(!fix2.contains("conflict"), "{fix2}");
    assert!(!fix2.contains("journal health"), "{fix2}");
    assert!(!fix2.contains("--from-scratch"), "{fix2}");
    assert!(!fix2.contains("journal reprocess"), "{fix2}");

    // 4. Failed + talent_stage_failed + started is still the started copy.
    record.status = solstone_core_journal_io::DailyUnitStatus::Failed;
    record.reason_code = Some("talent_stage_failed".into());
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let row3 = result("journal_caught_up", &c);
    let fix3 = row3.fix.as_deref().unwrap_or_default();
    assert_eq!(
        fix3,
        "entities:entities_review may have started an entity review change but did not confirm completion on 20251230/work; resolve the in-progress change before reprocessing"
    );
    assert!(!fix3.contains("after its automatic retry"), "{fix3}");
}

#[test]
fn journal_caught_up_names_any_daily_unit_stopped_by_an_owner_change() {
    let c = fixture();
    let root = &c.journal_path;
    let day = "20251230";
    configure_daily_work(root, Some("morning_briefing"));
    let seg_dir = root.join("chronicle").join(day).join("120000_60");
    fs::create_dir_all(seg_dir.join("talents")).unwrap();
    fs::write(seg_dir.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
    fs::create_dir_all(root.join("facets/work")).unwrap();
    fs::write(root.join("facets/work/facet.json"), r#"{"name":"work"}"#).unwrap();
    incomplete(&c, day);

    let coverage = solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
    let unit = coverage
        .units
        .iter()
        .find(|unit| unit.identity.name == "morning_briefing")
        .unwrap();
    let mut record = solstone_core_journal_io::DailyUnitRecord::new(
        unit.identity.clone(),
        &unit.evidence_revision,
        &unit.contract_digest,
    );
    record.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
    record.reason_code = Some("daily_owner_conflict".into());
    record.failure_count = 1;
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let row = result("journal_caught_up", &c);
    assert_eq!(
        row.fix.as_deref(),
        Some("morning_briefing stopped on 20251230; it can retry on the next eligible run")
    );

    record.failure_count = 2;
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let row = result("journal_caught_up", &c);
    assert_eq!(
        row.fix.as_deref(),
        Some(
            "morning_briefing stopped on 20251230 after its automatic retry; run solstone journal reprocess 20251230 --from-scratch"
        )
    );

    // A publication that started and never confirmed is not retried at all.
    record.failure_count = 1;
    record.receipts.push(serde_json::json!({
        "kind": "owner_action", "action_id": "0:test", "token": "tok", "state": "started"
    }));
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let row = result("journal_caught_up", &c);
    assert_eq!(
        row.fix.as_deref(),
        Some(
            "morning_briefing may have started a change but did not confirm completion on 20251230; resolve the in-progress change before reprocessing"
        )
    );
}

#[test]
fn journal_caught_up_selects_highest_review_severity() {
    let c = fixture();
    let root = &c.journal_path;
    configure_daily_work(root, Some("entities:entities_review"));
    fs::create_dir_all(root.join("facets/work")).unwrap();
    fs::write(root.join("facets/work/facet.json"), r#"{"name":"work"}"#).unwrap();

    let seed_day = |day: &str| {
        let seg_dir = root.join("chronicle").join(day).join("120000_60");
        fs::create_dir_all(seg_dir.join("talents")).unwrap();
        fs::write(seg_dir.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
        incomplete(&c, day);
    };
    seed_day("20251228");
    seed_day("20251229");
    seed_day("20251230");

    let save = |day: &str,
                status: solstone_core_journal_io::DailyUnitStatus,
                reason: Option<&str>,
                kind: Option<&str>,
                count: u32,
                started: bool| {
        let coverage =
            solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
        let unit = coverage
            .units
            .iter()
            .find(|unit| unit.identity.name == "entities:entities_review")
            .unwrap();
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            unit.identity.clone(),
            &unit.evidence_revision,
            &unit.contract_digest,
        );
        record.status = status;
        record.reason_code = reason.map(str::to_owned);
        record.owner_conflict_kind = kind.map(str::to_owned);
        record.failure_count = count;
        if started {
            record.receipts.push(serde_json::json!({
                "kind": "owner_action",
                "action_id": "0:test",
                "token": "tok",
                "state": "started"
            }));
        }
        solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    };

    save(
        "20251228",
        solstone_core_journal_io::DailyUnitStatus::Conflicting,
        Some("daily_owner_conflict"),
        Some("alias_claimed"),
        1,
        false,
    );
    save(
        "20251229",
        solstone_core_journal_io::DailyUnitStatus::Conflicting,
        Some("daily_owner_conflict"),
        Some("identity_changed"),
        2,
        false,
    );
    save(
        "20251230",
        solstone_core_journal_io::DailyUnitStatus::Unfinished,
        None,
        None,
        0,
        true,
    );

    let row = result("journal_caught_up", &c);
    let fix = row.fix.as_deref().unwrap_or_default();
    assert_eq!(
        fix,
        "entities:entities_review may have started an entity review change but did not confirm completion on 20251230/work; resolve the in-progress change before reprocessing"
    );
    assert!(!fix.contains("after its automatic retry"), "{fix}");
    assert!(!fix.contains("it will retry automatically"), "{fix}");

    save(
        "20251230",
        solstone_core_journal_io::DailyUnitStatus::Committed,
        None,
        None,
        0,
        false,
    );
    let row = result("journal_caught_up", &c);
    let fix = row.fix.as_deref().unwrap_or_default();
    assert_eq!(
        fix,
        "entities:entities_review stopped on 20251229/work with reason identity_changed after its automatic retry; run solstone journal reprocess 20251229 --unit entities:entities_review --facet work"
    );
    assert!(!fix.contains("it will retry automatically"), "{fix}");
}

#[test]
fn journal_caught_up_treats_committed_or_capped_started_receipt_as_ambiguous() {
    let c = fixture();
    let root = &c.journal_path;
    configure_daily_work(root, Some("entities:entities_review"));
    fs::create_dir_all(root.join("facets/work")).unwrap();
    fs::write(root.join("facets/work/facet.json"), r#"{"name":"work"}"#).unwrap();
    let day = "20251230";
    let seg_dir = root.join("chronicle").join(day).join("120000_60");
    fs::create_dir_all(seg_dir.join("talents")).unwrap();
    fs::write(seg_dir.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
    incomplete(&c, day);
    let coverage = solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
    let unit = coverage
        .units
        .iter()
        .find(|unit| unit.identity.name == "entities:entities_review")
        .unwrap();
    let started = serde_json::json!({
        "kind": "owner_action",
        "action_id": "0:test",
        "token": "tok",
        "state": "started"
    });
    for (status, reason, count) in [
        (
            solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
            None,
            0u32,
        ),
        (
            solstone_core_journal_io::DailyUnitStatus::Capped,
            Some("schema_invalid"),
            3u32,
        ),
    ] {
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            unit.identity.clone(),
            &unit.evidence_revision,
            &unit.contract_digest,
        );
        record.status = status;
        record.reason_code = reason.map(str::to_owned);
        record.failure_count = count;
        record.accepted = Some(solstone_core_journal_io::AcceptedDailyResult {
            evidence_revision: unit.evidence_revision.clone(),
            contract_digest: unit.contract_digest.clone(),
            status: solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
            packet_digest: Some("a".repeat(64)),
            generated_result: Some(serde_json::json!({"response":"[]","output":"[]"})),
            receipts: Vec::new(),
            committed_at_ms: 1,
        });
        record.receipts.push(started.clone());
        solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
        let coverage =
            solstone_core_system::daily_coverage::read_daily_coverage(root, day).unwrap();
        let review = coverage
            .units
            .iter()
            .find(|unit| unit.identity.name == "entities:entities_review")
            .unwrap();
        assert_eq!(
            review.state,
            solstone_core_system::daily_coverage::CoverageState::Outstanding
        );
        assert!(!review.state.is_current());
        let row = result("journal_caught_up", &c);
        assert_ne!(row.status, Status::Ok, "{status:?}");
        let fix = row.fix.as_deref().unwrap_or_default();
        assert_eq!(
            fix,
            "entities:entities_review may have started an entity review change but did not confirm completion on 20251230/work; resolve the in-progress change before reprocessing",
            "{status:?}"
        );
        assert!(!fix.contains("caught up"), "{status:?}: {fix}");
        assert!(!fix.contains("journal reprocess"), "{status:?}: {fix}");
    }
}

fn write_sensed_segment(context: &CheckContext, segment: &str, routed: bool) {
    let talents = context
        .journal_path
        .join("chronicle/20260920/default")
        .join(segment)
        .join("talents");
    fs::create_dir_all(&talents).unwrap();
    fs::write(talents.join("sense.json"), br#"{"density":"active"}"#).unwrap();
    let facets: &[u8] = if routed {
        br#"[{"facet":"personal","activity":"Met.","level":"high"}]"#
    } else {
        b"[]"
    };
    fs::write(talents.join("facets.json"), facets).unwrap();
}

#[test]
fn facet_routing_warns_when_active_segments_reach_no_facet() {
    let context = fixture();
    assert_eq!(result("facet_routing", &context).status, Status::Skip);
    write_sensed_segment(&context, "090000_300", true);
    assert_eq!(result("facet_routing", &context).status, Status::Ok);
    write_sensed_segment(&context, "091000_300", false);
    let warn = result("facet_routing", &context);
    assert_eq!(warn.status, Status::Warn);
    assert!(
        warn.detail.contains("1 of 2 active segments"),
        "{}",
        warn.detail
    );
}

#[test]
fn journal_caught_up_appends_single_unfinished_activity_on_completed_day() {
    let c = fixture();
    configure_daily_work(&c.journal_path, None);
    health(
        &c,
        "20251230",
        &[
            r#"{"event":"talent.fail","ts":100,"mode":"activity","name":"talent_a","facet":"work","activity":"meeting_1","reason_code":"failed"}"#,
        ],
    );
    let row = result("journal_caught_up", &c);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.starts_with(
        "recent work checked; 1 activity on 1 completed day couldn't finish processing"
    ));
}

#[test]
fn journal_caught_up_appends_multiple_unfinished_activities_across_completed_days() {
    let c = fixture();
    configure_daily_work(&c.journal_path, None);
    health(
        &c,
        "20251229",
        &[
            r#"{"event":"talent.fail","ts":100,"mode":"activity","name":"talent_a","facet":"work","activity":"meeting_1","reason_code":"failed"}"#,
        ],
    );
    health(
        &c,
        "20251230",
        &[
            r#"{"event":"talent.fail","ts":200,"mode":"activity","name":"talent_b","facet":"personal","activity":"meeting_2","reason_code":"failed"}"#,
        ],
    );
    let row = result("journal_caught_up", &c);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.starts_with(
        "recent work checked; 2 activities on 2 completed days couldn't finish processing"
    ));
}

#[test]
fn journal_caught_up_outside_window_exhausted_and_ambiguous_scenarios() {
    let c = fixture();
    let root = &c.journal_path;
    configure_daily_work(root, Some("entities:entities_review"));
    fs::create_dir_all(root.join("facets/work")).unwrap();
    fs::write(root.join("facets/work/facet.json"), r#"{"name":"work"}"#).unwrap();

    // 1. Permanent exhaustion outside window on 20251001: alias_claimed, attempt_day 20251001, count 2, reason daily_owner_conflict
    let day = "20251001";
    for i in 1..=30 {
        let d = format!("202512{:02}", i);
        let marker_path = root
            .join("chronicle")
            .join(&d)
            .join("health/daily_marker.json");
        fs::create_dir_all(marker_path.parent().unwrap()).unwrap();
        fs::write(
            marker_path,
            r#"{"version":1,"generation":1,"inputs_fingerprint":"abc"}"#,
        )
        .unwrap();
    }
    let marker_20251001 = root
        .join("chronicle")
        .join(day)
        .join("health/daily_marker.json");
    fs::create_dir_all(marker_20251001.parent().unwrap()).unwrap();
    fs::write(
        marker_20251001,
        r#"{"version":1,"generation":1,"inputs_fingerprint":"abc"}"#,
    )
    .unwrap();

    let units_dir = root.join("chronicle").join(day).join("health/daily-units");
    fs::create_dir_all(&units_dir).unwrap();
    let seg_dir = root.join("chronicle").join(day).join("120000_60");
    fs::create_dir_all(seg_dir.join("talents")).unwrap();
    fs::write(seg_dir.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();

    let identity = solstone_core_journal_io::DailyUnitIdentity::new(
        day,
        "entities:entities_review",
        Some("work".into()),
    );
    let (talent, apps) = solstone_core_system::daily_coverage::package_roots().unwrap();
    let config = solstone_core_system::daily_coverage::daily_configs(root, &talent, &apps)
        .unwrap()
        .into_iter()
        .find(|config| config.key == identity.name)
        .unwrap();
    let coverage = solstone_core_system::daily_coverage::read_unit_coverage(
        root,
        day,
        &config,
        identity.facet.as_deref(),
    )
    .unwrap();
    let mut record = solstone_core_journal_io::DailyUnitRecord::new(
        identity.clone(),
        coverage.evidence_revision,
        coverage.contract_digest,
    );
    record.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
    record.reason_code = Some("daily_owner_conflict".into());
    record.owner_conflict_kind = Some("alias_claimed".into());
    record.attempt_day = Some(day.into());
    record.failure_count = 2; // exhausted
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();

    let row = result("journal_caught_up", &c);
    assert_eq!(row.status, Status::Warn);
    assert!(
        row.detail
            .starts_with(&format!("daily unit outside the recent backlog on {day}"))
    );
    let fix = row.fix.as_deref().unwrap_or_default();
    assert!(
        fix.contains("entities:entities_review stopped on 20251001/work with reason alias_claimed after its automatic retry; run solstone journal reprocess 20251001 --unit entities:entities_review --facet work"),
        "unexpected fix: {fix}"
    );
    assert_eq!(fix.matches("--unit").count(), 1);

    // Changed inputs renew the planner's budget; doctor must not offer a reset.
    let current_revision = record.evidence_revision.clone();
    record.evidence_revision = "old-revision".into();
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let changed = result("journal_caught_up", &c);
    assert!(
        changed
            .fix
            .as_deref()
            .unwrap()
            .contains("next eligible run")
    );
    assert!(!changed.fix.as_deref().unwrap().contains("--unit"));
    record.evidence_revision = current_revision;

    // 2. Receipt-free same-day deferral (attempt_day is fixture's today, local_day(root, c.now)):
    // Remedy does NOT contain --unit and does NOT say automatic retry is exhausted.
    record.owner_conflict_kind = Some("merge_proposals_changed".into());
    record.attempt_day = Some(solstone_core_system::daily_coverage::local_day(root, c.now));
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let row_defer = result("journal_caught_up", &c);
    assert_eq!(row_defer.status, Status::Warn);
    let fix_defer = row_defer.fix.as_deref().unwrap_or_default();
    assert!(
        fix_defer.contains("it can retry on a later run after the local day changes"),
        "unexpected fix: {fix_defer}"
    );
    assert!(!fix_defer.contains("--unit"), "{fix_defer}");
    assert!(
        !fix_defer.contains("after its automatic retry"),
        "{fix_defer}"
    );

    // Reset attempt_day and kind for subsequent cases
    record.owner_conflict_kind = Some("alias_claimed".into());
    record.attempt_day = Some(day.into());

    // 3. If unit has uncommitted started receipt: ambiguous message, no --unit
    record.receipts.push(serde_json::json!({
        "kind": "owner_action",
        "action_id": "0:test",
        "state": "started"
    }));
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let row_amb = result("journal_caught_up", &c);
    assert_eq!(row_amb.status, Status::Warn);
    let fix_amb = row_amb.fix.as_deref().unwrap_or_default();
    assert!(
        fix_amb.contains("entities:entities_review may have started an entity review change but did not confirm completion on 20251001/work; resolve the in-progress change before reprocessing"),
        "unexpected fix: {fix_amb}"
    );
    assert!(!fix_amb.contains("--unit"), "{fix_amb}");

    // 4. A conflict found before its write, after earlier changes committed,
    // is retried as a unit; the new preparation keeps what committed.
    record.receipts.clear();
    record.receipts.push(serde_json::json!({
        "kind": "owner_action",
        "action_id": "0:test",
        "state": "committed"
    }));
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let row_cm = result("journal_caught_up", &c);
    assert_eq!(row_cm.status, Status::Warn);
    let fix_cm = row_cm.fix.as_deref().unwrap_or_default();
    assert_eq!(
        fix_cm,
        "entities:entities_review stopped on 20251001/work with reason alias_claimed; run solstone journal reprocess 20251001 --unit entities:entities_review --facet work"
    );

    // A confirmed started/committed pair is a committed change, not ambiguity.
    record.receipts.insert(
        0,
        serde_json::json!({
            "kind":"owner_action", "action_id":"0:test", "state":"started"
        }),
    );
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let paired = result("journal_caught_up", &c);
    assert_eq!(paired.fix.as_deref(), Some(fix_cm));

    // A recorded change a unit retry can't take names no retry.
    record.owner_conflict_kind = None;
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
    let unknown = result("journal_caught_up", &c);
    let fix_unknown = unknown.fix.as_deref().unwrap_or_default();
    assert!(
        fix_unknown.contains("entities:entities_review recorded a change on 20251001/work; resolve the recorded change before that day is redone"),
        "unexpected fix: {fix_unknown}"
    );
    assert!(!fix_unknown.contains("--unit"), "{fix_unknown}");
    record.owner_conflict_kind = Some("alias_claimed".into());

    let record_path = solstone_core_journal_io::daily_unit_record_path(root, &identity);
    for (field, value, expected) in [
        (
            "version",
            serde_json::json!(99),
            "unsupported record version",
        ),
        (
            "identity",
            serde_json::json!({"day":"20250930","name":"entities:entities_review","facet":"work"}),
            "record identity does not match its path",
        ),
    ] {
        let mut raw = serde_json::to_value(&record).unwrap();
        raw[field] = value;
        fs::write(&record_path, serde_json::to_vec(&raw).unwrap()).unwrap();
        let before = snapshot(root);
        let diagnostic = result("journal_caught_up", &c);
        assert_eq!(diagnostic.status, Status::Warn);
        assert!(
            diagnostic.detail.contains(expected),
            "{}",
            diagnostic.detail
        );
        assert_eq!(snapshot(root), before, "diagnostics preserve all files");
    }
    fs::write(&record_path, serde_json::to_vec(&record).unwrap()).unwrap();

    // 5. Malformed compact file whose bytes are unchanged, check is Warn, detail names failure, no renamed sibling appears
    let malformed_day = "20250915";
    let mal_units_dir = root
        .join("chronicle")
        .join(malformed_day)
        .join("health/daily-units");
    fs::create_dir_all(&mal_units_dir).unwrap();
    let mal_file = mal_units_dir.join("u-schedule.json");
    let mal_bytes = b"not valid json";
    fs::write(&mal_file, mal_bytes).unwrap();

    let row_mal = result("journal_caught_up", &c);
    assert_eq!(row_mal.status, Status::Warn);
    assert!(
        row_mal
            .detail
            .contains("malformed daily unit file u-schedule.json on day 20250915"),
        "detail: {}",
        row_mal.detail
    );
    assert_eq!(fs::read(&mal_file).unwrap(), mal_bytes);
    let entries = fs::read_dir(&mal_units_dir)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(entries.len(), 1);

    // 6. If talent is disabled or removed from config, record produces no warning
    fs::remove_dir_all(root.join("chronicle").join(malformed_day)).unwrap();
    configure_daily_work(root, None);
    let row_disabled = result("journal_caught_up", &c);
    assert_eq!(row_disabled.status, Status::Warn);
    // The unrelated never-made days still owe work; disabling this talent
    // removes its failed-unit warning, not those source-derived obligations.
    assert!(
        !row_disabled.detail.contains("u-schedule"),
        "{}",
        row_disabled.detail
    );
    assert!(
        !row_disabled.detail.contains("ambiguous"),
        "{}",
        row_disabled.detail
    );
}

#[test]
fn journal_caught_up_preserves_malformed_recent_record_through_backlog_coverage() {
    let c = fixture();
    let root = &c.journal_path;
    configure_daily_work(root, Some("entities:entities_review"));
    fs::create_dir_all(root.join("facets/work")).unwrap();
    fs::write(root.join("facets/work/facet.json"), "{}").unwrap();
    let day = "20251230";
    let segment = root.join(format!("chronicle/{day}/default/120000_60/talents"));
    fs::create_dir_all(&segment).unwrap();
    fs::write(segment.join("facets.json"), r#"[{"facet":"work"}]"#).unwrap();
    let identity = solstone_core_journal_io::DailyUnitIdentity::new(
        day,
        "entities:entities_review",
        Some("work".into()),
    );
    let path = solstone_core_journal_io::daily_unit_record_path(root, &identity);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, "malformed synthetic record").unwrap();
    let before = snapshot(root);
    let row = result("journal_caught_up", &c);
    assert_eq!(row.status, Status::Warn);
    assert!(
        row.detail.contains("couldn't fully determine"),
        "{}",
        row.detail
    );
    assert_eq!(snapshot(root), before);
}

#[test]
fn journal_caught_up_reset_remedy_preserves_facet_and_requires_a_past_day() {
    for day in ["20251001", "20260101", "20260102"] {
        let mut c = fixture();
        c.journal_path = fs::canonicalize(&c.journal_path).unwrap();
        let root = &c.journal_path;
        configure_daily_work(root, Some("entities:entities_review"));
        // Windows strips a trailing space from a directory name, so the
        // quoting case keeps it only where the filesystem can hold it.
        let facet = if cfg!(windows) {
            "O'Brien Team"
        } else {
            "O'Brien Team "
        };
        fs::create_dir_all(root.join("facets").join(facet)).unwrap();
        fs::write(root.join("facets").join(facet).join("facet.json"), "{}").unwrap();
        let segment = root.join(format!("chronicle/{day}/default/120000_60/talents"));
        fs::create_dir_all(&segment).unwrap();
        fs::write(
            segment.join("facets.json"),
            serde_json::to_vec(&serde_json::json!([
                {"facet":facet}
            ]))
            .unwrap(),
        )
        .unwrap();
        let (talent, apps) = solstone_core_system::daily_coverage::package_roots().unwrap();
        let config = solstone_core_system::daily_coverage::daily_configs(root, &talent, &apps)
            .unwrap()
            .into_iter()
            .find(|config| config.key == "entities:entities_review")
            .unwrap();
        let coverage = solstone_core_system::daily_coverage::read_unit_coverage(
            root,
            day,
            &config,
            Some(facet),
        )
        .unwrap();
        let mut record = solstone_core_journal_io::DailyUnitRecord::new(
            coverage.identity,
            coverage.evidence_revision,
            coverage.contract_digest,
        );
        record.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
        record.failure_count = 2;
        record.owner_conflict_kind = Some("alias_claimed".into());
        solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
        let before = snapshot(root);
        let row = result("journal_caught_up", &c);
        assert_eq!(row.status, Status::Warn, "day={day}");
        let fix = row.fix.unwrap();
        if day < "20260101" {
            #[cfg(windows)]
            let quoted = "--facet 'O''Brien Team'";
            #[cfg(not(windows))]
            let quoted = "--facet 'O'\\''Brien Team '";
            assert!(fix.contains(quoted), "{fix}");
        } else {
            assert!(!fix.contains("--unit"), "past-only reset is invalid: {fix}");
        }
        assert_eq!(snapshot(root), before);
    }
}

#[test]
fn journal_caught_up_outside_window_inactive_facet_produces_no_alarm() {
    let c = fixture();
    let root = &c.journal_path;
    configure_daily_work(root, Some("entities:entities_review"));
    // Facet is not created or inactive on that day
    let day = "20251001";
    let units_dir = root.join("chronicle").join(day).join("health/daily-units");
    fs::create_dir_all(&units_dir).unwrap();

    let identity = solstone_core_journal_io::DailyUnitIdentity::new(
        day,
        "entities:entities_review",
        Some("work".into()),
    );
    let mut record =
        solstone_core_journal_io::DailyUnitRecord::new(identity.clone(), "rev-1", "digest-1");
    record.status = solstone_core_journal_io::DailyUnitStatus::Conflicting;
    record.owner_conflict_kind = Some("identity_changed".into());
    record.failure_count = 2;
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();

    let row = result("journal_caught_up", &c);
    assert_eq!(row.status, Status::Warn);
    assert!(row.detail.starts_with("recent work checked"));
}

#[test]
fn whole_journal_progress_requires_fresh_complete_inspection_and_reports_each_band() {
    let context = fixture();
    let mut report = solstone_core_system::work_inventory::WorkInventory {
        as_of_ms: context.now.as_millisecond(),
        complete: true,
        ..Default::default()
    };
    report.publish(&context.journal_path).unwrap();
    let row = result("journal_caught_up", &context);
    assert_eq!(row.status, Status::Ok);
    assert!(row.detail.contains("inspected 0 of 0 days"));
    let as_of = solstone_core_time::utc_minute_display(report.as_of_ms);
    assert!(row.detail.contains(&as_of), "{}", row.detail);
    assert!(!row.detail.contains(&report.as_of_ms.to_string()));
    for band in 1..=6 {
        assert!(row.detail.contains(&format!("band {band}:")));
    }
    report.bands[4].segments_owed = 2;
    report.bands[4].permission_held = 2;
    report.publish(&context.journal_path).unwrap();
    let row = result("journal_caught_up", &context);
    assert_eq!(row.status, Status::Warn);
    assert!(!row.detail.starts_with("caught up"));
    report.bands[4] = Default::default();
    report.complete = false;
    report.publish(&context.journal_path).unwrap();
    assert_eq!(status("journal_caught_up", &context), Status::Warn);
    report.complete = true;
    report.as_of_ms -= 180_001;
    report.publish(&context.journal_path).unwrap();
    assert_eq!(status("journal_caught_up", &context), Status::Warn);
}

#[test]
fn journal_caught_up_omits_set_aside_when_holds_are_empty_and_shows_it_when_present() {
    let context = fixture();
    let now_ms = context.now.as_millisecond();
    for (complete, fresh, expected_tail) in [
        (true, true, "whole-journal inspection"),
        (true, false, "whole-journal inspection; last known progress"),
        (false, true, "incomplete inspection"),
        (false, false, "incomplete inspection; last known progress"),
    ] {
        let report = solstone_core_system::work_inventory::WorkInventory {
            as_of_ms: if fresh { now_ms } else { now_ms - 180_001 },
            complete,
            ..Default::default()
        };
        report.publish(&context.journal_path).unwrap();
        let row = result("journal_caught_up", &context);
        assert!(
            !row.detail.contains("set aside:"),
            "complete={complete} fresh={fresh} detail={}",
            row.detail
        );
        assert!(
            row.detail.ends_with(expected_tail),
            "complete={complete} fresh={fresh} detail={}",
            row.detail
        );
    }

    let report_with_hold = solstone_core_system::work_inventory::WorkInventory {
        as_of_ms: now_ms,
        complete: true,
        holds: vec![solstone_core_system::work_inventory::WorkHold {
            day: "20260101".to_owned(),
            segment: None,
            stream: None,
            band: solstone_core_journal_config::work_priority::WorkBand::Recent,
            reason: "waiting_for_model".to_owned(),
            retry_unit: None,
        }],
        ..Default::default()
    };
    report_with_hold.publish(&context.journal_path).unwrap();
    let row = result("journal_caught_up", &context);
    assert_eq!(row.status, Status::Warn);
    assert!(
        row.detail
            .ends_with("whole-journal inspection; set aside: 20260101: waiting_for_model"),
        "detail={}",
        row.detail
    );
}

#[test]
fn journal_caught_up_warns_on_backfill_consolidation_failure_and_malformed_state() {
    let context = fixture();
    let now_ms = context.now.as_millisecond();
    let clean_report = solstone_core_system::work_inventory::WorkInventory {
        as_of_ms: now_ms,
        complete: true,
        ..Default::default()
    };
    clean_report.publish(&context.journal_path).unwrap();

    // Clean stamp stays Ok.
    let stamp = solstone_core_system::backfill_span_state::state_path(&context.journal_path);
    std::fs::create_dir_all(stamp.parent().unwrap()).unwrap();
    std::fs::write(&stamp, r#"{"day_count":2,"total_bytes":100}"#).unwrap();
    let ok_row = result("journal_caught_up", &context);
    assert_eq!(ok_row.status, Status::Ok, "detail={}", ok_row.detail);

    // Persisted failure turns Ok into Warn with detail and fix.
    std::fs::write(
        &stamp,
        r#"{"day_count":2,"failed":"work entities 20210510: invalid JSON"}"#,
    )
    .unwrap();
    let failed_row = result("journal_caught_up", &context);
    assert_eq!(failed_row.status, Status::Warn);
    assert!(
        failed_row
            .detail
            .contains("work entities 20210510: invalid JSON"),
        "detail={}",
        failed_row.detail
    );
    assert!(failed_row.fix.is_some());

    // Malformed state file also warns.
    std::fs::write(&stamp, "{").unwrap();
    let bad_row = result("journal_caught_up", &context);
    assert_eq!(bad_row.status, Status::Warn);
    assert!(bad_row.fix.is_some());

    // Clear stamp and verify a held entities:detection retry unit in inventory warns too.
    std::fs::remove_file(&stamp).unwrap();
    let held_report = solstone_core_system::work_inventory::WorkInventory {
        as_of_ms: now_ms,
        complete: true,
        holds: vec![solstone_core_system::work_inventory::WorkHold {
            day: "20261129".to_owned(),
            segment: Some("120000_300".to_owned()),
            stream: Some("default".to_owned()),
            band: solstone_core_journal_config::work_priority::WorkBand::Now,
            reason: "entities:detection".to_owned(),
            retry_unit: Some("unit-detection-1".to_owned()),
        }],
        ..Default::default()
    };
    held_report.publish(&context.journal_path).unwrap();
    let held_row = result("journal_caught_up", &context);
    assert_eq!(held_row.status, Status::Warn);
    assert!(
        held_row.detail.contains("unit-detection-1"),
        "detail={}",
        held_row.detail
    );
}

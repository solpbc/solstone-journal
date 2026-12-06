// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Native child-visible queue capability proof; never records credential values.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use solstone_core_system::cap::DefaultCapResolver;
use solstone_core_system::process::{ReadFileGrant, ReadFileGrantKind};
use solstone_core_system::provider_runtime::*;
use solstone_core_system::queue::{SystemProcessStateProbe, TaskQueue, TaskQueueOptions};
use solstone_core_system::request::{BusTaskRequest, ExecutionRequest, WireTaskRequest};

pub fn probe(mut args: impl Iterator<Item = String>) {
    let _admission = solstone_core_system::process::receive_windows_launch()
        .expect("native queued child admission");
    assert_eq!(args.next().as_deref(), Some("--queue-auth-probe"));
    let root = PathBuf::from(args.next().expect("proof root"));
    let tag = args.next().expect("proof tag");
    let expected = args.next().expect("capability expectation");
    assert_eq!(std::env::var("KEEP_QUEUE_ENV").as_deref(), Ok("preserved"));
    for key in ["TOKEN", "NONCE", "PORT"] {
        assert!(
            std::env::var(format!("SOLSTONE_PARAKEET_AUTH_{key}"))
                .unwrap_or_default()
                .is_empty(),
            "legacy per-launch auth env vars must never be injected under private-pipe IPC"
        );
    }
    assert!(
        !root.join("health/parakeet-cpp.port").exists(),
        "private-pipe IPC must not publish a loopback port file"
    );
    let result = if expected == "none" {
        if tag == "revoked" {
            assert!(
                probe_parakeet_cpp_server(&root, Duration::from_millis(500)).is_err(),
                "stopped Parakeet pipe must not answer health"
            );
        }
        serde_json::json!({"capability":"unavailable"})
    } else {
        assert!(
            std::env::var_os(solstone_core_journal_config::work_priority::WORK_PRIORITY_ENV)
                .is_some()
        );
        probe_parakeet_cpp_server(&root, Duration::from_secs(5))
            .expect("authenticated private-pipe health probe");
        serde_json::json!({"status":"ready"})
    };
    let output = root.join(format!("{tag}.json"));
    let mut file = std::fs::File::create_new(output).expect("new proof artifact");
    file.write_all(
        serde_json::to_string(&result)
            .expect("proof JSON")
            .as_bytes(),
    )
    .expect("proof output");
}

fn submit(
    queue: &TaskQueue,
    root: &Path,
    program: &Path,
    tag: &str,
    expected: &str,
    wav: Option<&str>,
) {
    let mut command = vec![
        program.display().to_string(),
        "journal".into(),
        "think".into(),
        "--queue-auth-probe".into(),
        root.display().to_string(),
        tag.into(),
        expected.into(),
    ];
    if let Some(wav) = wav {
        command.push(wav.into());
    }
    let request = BusTaskRequest::decode(
        WireTaskRequest {
            cmd: Some(command),
            reference: Some(tag.into()),
            ..Default::default()
        },
        tag,
    )
    .expect("queue request");
    queue.submit(ExecutionRequest::Bus(request));
    let deadline = Instant::now() + Duration::from_secs(150);
    while !queue.history().iter().any(|entry| entry.reference == tag) {
        assert!(Instant::now() < deadline, "queue proof deadline");
        // Match supervisor ticks: an exited root can briefly precede the Job's
        // quiescence counter, and held completions need a later proof check.
        queue.enforce_deadlines(Instant::now());
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        root.join(format!("{tag}.json")).is_file(),
        "queued child did not produce its proof artifact: {:?}",
        queue.history().iter().find(|entry| entry.reference == tag)
    );
}

pub fn run(mut args: impl Iterator<Item = String>) {
    let root = PathBuf::from(args.next().expect("proof root"));
    let real_package = args.next().map(PathBuf::from);
    let wav = args.next();
    let bin = std::env::current_exe()
        .expect("fixture executable")
        .parent()
        .expect("fixture bin")
        .to_path_buf();
    std::fs::create_dir_all(root.join("config")).expect("config directory");
    std::fs::create_dir_all(root.join("health")).expect("health directory");
    std::fs::write(root.join("config/journal.json"), br#"{"providers":{"active":{"provider":"local"}},"processing":{"gate":{"time_window":{"enabled":false}}}}"#).expect("local work permission");
    let grant_file = std::fs::File::open(root.join("config/journal.json")).expect("retained file");
    let shared = Arc::new(ParakeetRuntimeShared::default());
    let options = || TaskQueueOptions {
        read_file_grants: vec![
            ReadFileGrant::try_clone_read_only(
                ReadFileGrantKind::SpeakersAnalyzeGeneration,
                &grant_file,
            )
            .expect("read-only grant"),
        ],
        journal_root: root.clone(),
        cap_resolver: Arc::new(DefaultCapResolver::new(Duration::from_secs(180))),
        process_state_probe: Arc::new(SystemProcessStateProbe),
        queue_sink: None,
        process_sink: None,
        ready: false,
        before_deadline_commit: None,
        task_binary: Some(bin.join("solstone.exe")),
        child_environment: BTreeMap::from([
            (
                OsString::from("Solstone_Parakeet_Auth_Token"),
                "stale-token".into(),
            ),
            ("solstone_parakeet_auth_nonce".into(), "stale-nonce".into()),
            ("SOLSTONE_PARAKEET_AUTH_PORT".into(), "1".into()),
            ("KEEP_QUEUE_ENV".into(), "preserved".into()),
        ]),
    };
    let queue = TaskQueue::with_parakeet_runtime(options(), Arc::clone(&shared));
    let unbound = TaskQueue::new(options());
    let package = real_package.unwrap_or_else(|| root.to_path_buf());
    let (binary, model) = if wav.is_some() {
        (
            package.join("bin/solstone-core-parakeet-serve.exe"),
            package.join("lib/solstone_journal_models/assets/parakeet/tdt-0.6b-v3-q8_0.gguf"),
        )
    } else {
        let model = root.join("model.bin");
        std::fs::write(&model, "test-ready").expect("fixture model");
        (bin.join("solstone-core-parakeet-serve.exe"), model)
    };
    let mut lifecycle = ParakeetLifecycleSeam::with_timeouts(
        Arc::clone(&shared),
        Arc::new(SystemRuntimeClock::default()),
        Duration::from_secs(30),
        Duration::from_millis(20),
        Duration::from_secs(5),
    )
    .with_journal(&root);
    let mut state = ProviderRuntimeState::new(ProviderName::Parakeet);
    // Stop generation 1 before starting generation 2: the private named pipe is a
    // singleton owner-scoped endpoint bound to the journal installation.
    let mut active_launch: Option<(ProviderFence, ManagedProcess)> = None;
    for generation in 1..=2 {
        if let Some((prev_fence, prev_managed)) = active_launch.take() {
            state.pending_stop_request = Some(ProviderStopCleanupRequest {
                managed: prev_managed,
                reason_code: ReasonCode::known("intent-removed"),
                target_phase: RuntimePhase::Stopped,
                target_reason_code: None,
                admission_exclusive: false,
                orphaned_start_outcome: false,
            });
            lifecycle.dispatch_stop(&state, &prev_fence);
            assert_eq!(
                shared.wait_for_stop_cleanup_result(&prev_fence).status,
                StopCleanupStatus::Stopped
            );
        }
        let fingerprint = format!("queue-proof-{generation}");
        state.desired_fingerprint = Some(fingerprint.clone());
        shared.record_launch_request(
            Some(fingerprint.clone()),
            ParakeetLaunchConfig {
                binary_backend: "cpu".into(),
                env_updates: BTreeMap::from([
                    ("PARAKEET_ATT_CONTEXT".into(), "128".into()),
                    ("PARAKEET_DEVICE".into(), "cpu".into()),
                    ("PARAKEET_SUBSAMPLING_TILE".into(), "256".into()),
                ]),
                gpu_index: None,
                binary_path: binary.clone(),
                model_path: model.clone(),
                package_root: Some(package.clone()),
                journal_path: root.clone(),
                threads: 4,
                desired_fingerprint_json: "{}".into(),
                desired_fingerprint_sha256: fingerprint.clone(),
                placement: ParakeetPlacement::Cpu,
            },
        );
        let fence = ProviderFence {
            incarnation: "queue-proof".into(),
            generation,
            fingerprint: Some(fingerprint),
            attempt: 1,
        };
        lifecycle.dispatch_start(&state, &fence);
        let managed = shared
            .wait_for_launch_result(&fence)
            .managed
            .expect("ready native provider");
        assert!(
            shared.sense_child_environment().is_none(),
            "private-pipe IPC must not rotate Sense credentials"
        );
        queue.set_ready();
        submit(
            &queue,
            &root,
            &bin.join("solstone.exe"),
            &format!("authenticated-{generation}"),
            "ready",
            wav.as_deref(),
        );
        active_launch = Some((fence, managed));
    }
    let outside = root.join("outside/solstone.exe");
    std::fs::create_dir_all(outside.parent().expect("outside directory"))
        .expect("outside directory");
    std::fs::copy(bin.join("solstone.exe"), &outside).expect("unrelated same-basename executable");
    submit(&queue, &root, &outside, "unrelated", "none", None);
    unbound.set_ready();
    submit(
        &unbound,
        &root,
        &bin.join("solstone.exe"),
        "unbound",
        "none",
        None,
    );
    if let Some((fence, managed)) = active_launch.take() {
        state.pending_stop_request = Some(ProviderStopCleanupRequest {
            managed,
            reason_code: ReasonCode::known("intent-removed"),
            target_phase: RuntimePhase::Stopped,
            target_reason_code: None,
            admission_exclusive: false,
            orphaned_start_outcome: false,
        });
        lifecycle.dispatch_stop(&state, &fence);
        assert_eq!(
            shared.wait_for_stop_cleanup_result(&fence).status,
            StopCleanupStatus::Stopped
        );
    }
    submit(
        &queue,
        &root,
        &bin.join("solstone.exe"),
        "revoked",
        "none",
        None,
    );
    queue.shutdown();
    unbound.shutdown();
    println!("PARAKEET_QUEUE_CAPABILITY_PROOF=pass");
}

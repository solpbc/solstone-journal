// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Process-boundary integration tests for `solstone-core-parakeet-serve` against a
//! compiled C stub implementing the controlled `libparakeet` C API (ABI v10).

#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_json::Value;
use solstone_core_parakeet_serve::{BackendKind, ServeOptions};
use solstone_core_parakeet_wire::transport::unix::{
    ResolvedUnixSocket, UnixSocketLease, resolve_unix_socket_path,
};
use solstone_core_parakeet_wire::transport::{ClientError, connect_journal, connect_resolved_unix};
use solstone_core_parakeet_wire::{
    ErrorCode, Frame, HealthResponse, HealthStatus, MessageKind, ShutdownRequest, read_frame,
    sha256_hex, write_frame,
};

fn helper_bin() -> &'static str {
    env!("CARGO_BIN_EXE_solstone-core-parakeet-serve")
}

fn stub_source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/parakeet_stub.c")
}

fn compile_stub(output: &Path, extra_flags: &[&str]) {
    let compiler = std::env::var("CC").unwrap_or_else(|_| "cc".to_owned());
    let mut cmd = Command::new(&compiler);
    if cfg!(target_os = "macos") {
        cmd.arg("-dynamiclib");
    } else {
        cmd.args(["-shared", "-fPIC"]);
    }
    cmd.args(extra_flags)
        .arg(stub_source())
        .arg("-o")
        .arg(output);
    let res = cmd
        .output()
        .unwrap_or_else(|err| panic!("failed to run C compiler '{compiler}': {err}"));
    assert!(
        res.status.success(),
        "failed to compile stub: {}",
        String::from_utf8_lossy(&res.stderr)
    );
}

fn lib_filename() -> &'static str {
    if cfg!(target_os = "macos") {
        "libparakeet.dylib"
    } else {
        "libparakeet.so"
    }
}

fn base_serve_cmd(
    journal: &Path,
    model: &Path,
    lib: &Path,
    backend: &str,
    threads: &str,
) -> Command {
    let mut cmd = Command::new(helper_bin());
    cmd.args([
        "serve",
        "--journal",
        journal.to_str().unwrap(),
        "--model",
        model.to_str().unwrap(),
        "--backend",
        backend,
        "--threads",
        threads,
    ])
    .env("SOLSTONE_PARAKEET_LIB", lib)
    .env("PARAKEET_ATT_CONTEXT", "128")
    .stdin(Stdio::null())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());
    if backend == "cpu" {
        cmd.env("PARAKEET_SUBSAMPLING_TILE", "256")
            .env("PARAKEET_DEVICE", "cpu");
    }
    cmd
}

struct ChildGuard(Option<Child>);

impl ChildGuard {
    fn new(child: Child) -> Self {
        Self(Some(child))
    }

    fn wait_exit(mut self, timeout: Duration) -> std::process::ExitStatus {
        let mut child = self.0.take().unwrap();
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                return status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("helper did not exit within {timeout:?}");
            }
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    fn pid(&self) -> u32 {
        self.0.as_ref().unwrap().id()
    }
}

impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

async fn wait_connect(
    journal: &Path,
    timeout: Duration,
) -> solstone_core_parakeet_wire::transport::ParakeetClient {
    let deadline = Instant::now() + timeout;
    loop {
        match connect_journal(journal, Duration::from_millis(200)).await {
            Ok(client) => return client,
            Err(_) if Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Err(err) => panic!("failed to connect to helper within {timeout:?}: {err}"),
        }
    }
}

async fn wait_ready(
    client: &mut solstone_core_parakeet_wire::transport::ParakeetClient,
    timeout: Duration,
) -> solstone_core_parakeet_wire::HealthResponse {
    let deadline = Instant::now() + timeout;
    loop {
        let health = client.health(Duration::from_secs(2)).await.unwrap();
        if health.status == HealthStatus::Ready {
            return health;
        }
        assert!(Instant::now() < deadline, "helper stayed in loading state");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

async fn wait_until(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "waited too long for {what}");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[test]
fn version_help_probe_abi_symbol_and_hash_gates() {
    let ver = Command::new(helper_bin())
        .arg("--version")
        .output()
        .unwrap();
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains("solstone-core-parakeet-serve"));

    let help = Command::new(helper_bin()).arg("--help").output().unwrap();
    assert!(help.status.success());

    let dir = tempfile::tempdir_in("/var/tmp").unwrap();
    let good_lib = dir.path().join(lib_filename());
    compile_stub(&good_lib, &[]);

    // Valid probe exits 0 with ABI 10 and version.
    let out = Command::new(helper_bin())
        .args(["probe", "--backend", "cpu"])
        .env("SOLSTONE_PARAKEET_LIB", &good_lib)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "probe stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["ok"], true);
    assert_eq!(json["abi_version"], 10);
    assert_eq!(json["lib_version"], "0.6.1-stub");

    // Matching SHA-256 passes; wrong SHA-256 fails BEFORE dlopen (constructor marker absent).
    let good_hash = sha256_hex(&fs::read(&good_lib).unwrap());
    let ok_hash = Command::new(helper_bin())
        .args(["probe", "--backend", "cpu"])
        .env("SOLSTONE_PARAKEET_LIB", &good_lib)
        .env("SOLSTONE_PARAKEET_EXPECTED_SHA256", &good_hash)
        .output()
        .unwrap();
    assert!(ok_hash.status.success());

    let ctor_marker = dir.path().join("ctor-ran");
    let bad_hash = Command::new(helper_bin())
        .args(["probe", "--backend", "cpu"])
        .env("SOLSTONE_PARAKEET_LIB", &good_lib)
        .env("SOLSTONE_PARAKEET_EXPECTED_SHA256", "0".repeat(64))
        .env("STUB_CTOR_MARKER", &ctor_marker)
        .output()
        .unwrap();
    assert!(!bad_hash.status.success());
    assert!(
        !ctor_marker.exists(),
        "SHA-256 mismatch must fail before dlopen runs library constructors"
    );

    // ABI mismatch fails closed.
    let bad_abi = dir.path().join(format!("bad_abi_{}", lib_filename()));
    compile_stub(&bad_abi, &["-DPARAKEET_TEST_ABI=9"]);
    let abi_out = Command::new(helper_bin())
        .args(["probe", "--backend", "cpu"])
        .env("SOLSTONE_PARAKEET_LIB", &bad_abi)
        .output()
        .unwrap();
    assert!(!abi_out.status.success());
    let abi_json: Value = serde_json::from_slice(&abi_out.stdout).unwrap();
    assert_eq!(abi_json["error_code"], "abi_mismatch");

    // Missing required symbol fails closed.
    let missing_sym = dir.path().join(format!("missing_{}", lib_filename()));
    compile_stub(&missing_sym, &["-DPARAKEET_TEST_OMIT_SHUTDOWN"]);
    let sym_out = Command::new(helper_bin())
        .args(["probe", "--backend", "cpu"])
        .env("SOLSTONE_PARAKEET_LIB", &missing_sym)
        .output()
        .unwrap();
    assert!(!sym_out.status.success());
    let sym_json: Value = serde_json::from_slice(&sym_out.stdout).unwrap();
    assert_eq!(sym_json["error_code"], "missing_symbol");

    // Missing placement env fails with usage exit code 2 BEFORE opening library.
    let model = dir.path().join("model.gguf");
    fs::write(&model, b"fixture").unwrap();
    let journal = dir.path().join("j");
    fs::create_dir_all(&journal).unwrap();
    for (backend, env_pairs) in [
        ("cpu", vec![]),
        ("cpu", vec![("PARAKEET_ATT_CONTEXT", "128")]),
        (
            "cpu",
            vec![
                ("PARAKEET_ATT_CONTEXT", "128"),
                ("PARAKEET_SUBSAMPLING_TILE", "256"),
            ],
        ),
    ] {
        let mut cmd = Command::new(helper_bin());
        cmd.args([
            "serve",
            "--journal",
            journal.to_str().unwrap(),
            "--model",
            model.to_str().unwrap(),
            "--backend",
            backend,
            "--threads",
            "2",
        ])
        .env_remove("PARAKEET_ATT_CONTEXT")
        .env_remove("PARAKEET_SUBSAMPLING_TILE")
        .env_remove("PARAKEET_DEVICE")
        .env("SOLSTONE_PARAKEET_LIB", &good_lib)
        .env("STUB_CTOR_MARKER", &ctor_marker);
        for (k, v) in env_pairs {
            cmd.env(k, v);
        }
        let status = cmd.output().unwrap().status;
        assert_eq!(status.code(), Some(2));
        assert!(!ctor_marker.exists());
    }
}

#[cfg(target_os = "linux")]
#[test]
fn probe_classifies_unloadable_openmp_and_gpu_loader_with_exit_69() {
    let dir = tempfile::tempdir_in("/var/tmp").unwrap();
    let compiler = std::env::var("CC").unwrap_or_else(|_| "cc".to_owned());

    for (soname, backend, expected_code) in [
        ("libgomp.so.1", "cpu", "openmp_runtime_unavailable"),
        ("libvulkan.so.1", "vulkan", "vulkan_loader_unavailable"),
    ] {
        let case_dir = dir.path().join(expected_code);
        let link_dir = case_dir.join("link");
        let shadow_dir = case_dir.join("shadow");
        fs::create_dir_all(&link_dir).unwrap();
        fs::create_dir_all(&shadow_dir).unwrap();

        // Build a minimal dummy DSO carrying the exact SONAME so the stub acquires DT_NEEDED.
        let dummy_c = link_dir.join("dummy.c");
        fs::write(&dummy_c, "int pk_dummy_sym(void) { return 0; }\n").unwrap();
        let dummy_so = link_dir.join(soname);
        let st = Command::new(&compiler)
            .args(["-shared", "-fPIC", &format!("-Wl,-soname,{soname}")])
            .arg(&dummy_c)
            .arg("-o")
            .arg(&dummy_so)
            .status()
            .unwrap();
        assert!(st.success());

        let stub_so = case_dir.join("libparakeet.so");
        let st = Command::new(&compiler)
            .args(["-shared", "-fPIC", "-Wl,--no-as-needed"])
            .arg(stub_source())
            .arg(&dummy_so)
            .arg("-o")
            .arg(&stub_so)
            .status()
            .unwrap();
        assert!(st.success());

        // Shadow the SONAME with a 0-byte file in LD_LIBRARY_PATH so glibc fails dlopen
        // citing the exact SONAME even when the build host has the real system library.
        fs::write(shadow_dir.join(soname), b"").unwrap();
        let out = Command::new(helper_bin())
            .args(["probe", "--backend", backend])
            .env("SOLSTONE_PARAKEET_LIB", &stub_so)
            .env("LD_LIBRARY_PATH", &shadow_dir)
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(69),
            "expected exit 69 for {soname}, stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let json: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(json["ok"], false);
        assert_eq!(json["error_code"], expected_code);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn full_lifecycle_0755_health_loading_gate_threads_busy_output_cap_and_shutdown() {
    let dir = tempfile::tempdir_in("/var/tmp").unwrap();
    let lib = dir.path().join(lib_filename());
    compile_stub(&lib, &[]);
    let model = dir.path().join("model.gguf");
    fs::write(&model, b"weights").unwrap();
    let trace = dir.path().join("trace.log");

    // Existing 0o755 health/ directory must stay 0o755 while socket is 0o600 + parakeet.bind.lock.
    let journal = dir.path().join("j");
    let health_dir = journal.join("health");
    fs::create_dir_all(&health_dir).unwrap();
    fs::set_permissions(&health_dir, fs::Permissions::from_mode(0o755)).unwrap();

    let mut cmd = base_serve_cmd(&journal, &model, &lib, "cpu", "3");
    cmd.args(["--max-output-bytes", "512"])
        .env("SOLSTONE_JOURNAL_SOCKET", "")
        .env("STUB_TRACE_FILE", &trace)
        .env("STUB_DEVICE", "CPU")
        .env("STUB_LOAD_SLEEP_MS", "250")
        .env("STUB_TRANSCRIBE_SLEEP_MS", "150")
        .env("STUB_BIG_OUTPUT_ON_LEN", "32")
        .env("STUB_BIG_OUTPUT_BYTES", "1024");
    let guard = ChildGuard::new(cmd.spawn().unwrap());

    let mut client = wait_connect(&journal, Duration::from_secs(5)).await;
    // Verify loading gate returns status=loading and rejects transcribe with NotReady.
    let first_health = client.health(Duration::from_secs(2)).await.unwrap();
    if first_health.status == HealthStatus::Loading {
        let err = client
            .transcribe_pcm(1, &[0.1, 0.2], Duration::from_secs(2))
            .await
            .unwrap_err();
        assert_eq!(err.remote_code(), Some(ErrorCode::NotReady));
        assert!(err.is_retryable());
    }

    let ready = wait_ready(&mut client, Duration::from_secs(5)).await;
    assert_eq!(ready.abi_version, 10);
    assert_eq!(ready.threads, 3);
    assert_eq!(ready.device, "CPU");

    // Check 0o755 health dir unchanged, socket 0o600, lock parakeet.bind.lock exists.
    assert_eq!(fs::metadata(&health_dir).unwrap().mode() & 0o777, 0o755);
    let sock_path = health_dir.join("parakeet.sock");
    assert_eq!(
        fs::symlink_metadata(&sock_path).unwrap().mode() & 0o777,
        0o600
    );
    assert!(health_dir.join("parakeet.bind.lock").is_file());

    // Concurrency 1, queue depth 0: 2nd concurrent call immediately gets Busy while health works.
    let journal_bg = journal.clone();
    let slow_call = tokio::spawn(async move {
        let mut c = connect_journal(&journal_bg, Duration::from_secs(2))
            .await
            .unwrap();
        c.transcribe_pcm(10, &[0.0_f32; 16], Duration::from_secs(5))
            .await
    });
    tokio::time::sleep(Duration::from_millis(40)).await;
    let busy_err = client
        .transcribe_pcm(11, &[0.0_f32; 16], Duration::from_secs(2))
        .await
        .unwrap_err();
    assert_eq!(busy_err.remote_code(), Some(ErrorCode::Busy));
    assert!(busy_err.is_retryable());
    assert_eq!(
        client.health(Duration::from_secs(2)).await.unwrap().status,
        HealthStatus::Ready
    );
    let (meta, tr) = slow_call.await.unwrap().unwrap();
    assert_eq!(meta.request_id, 10);
    assert_eq!(tr.text, "hello world");
    assert_eq!(tr.words[0].word, "hello");
    assert_eq!(tr.words[0].conf, Some(0.95));
    assert_eq!(tr.words[1].conf, None);

    // Output > max_output_bytes yields OutputTooLarge without crashing the helper.
    let too_big = client
        .transcribe_pcm(12, &[0.0_f32; 32], Duration::from_secs(5))
        .await
        .unwrap_err();
    assert_eq!(too_big.remote_code(), Some(ErrorCode::OutputTooLarge));
    assert!(!too_big.is_retryable());

    // Reused connection still serves another normal request right after OutputTooLarge.
    let (meta2, tr2) = client
        .transcribe_pcm(13, &[0.25_f32; 8], Duration::from_secs(5))
        .await
        .unwrap();
    assert_eq!(meta2.request_id, 13);
    assert_eq!(tr2.text, "hello world");

    // Orderly ShutdownRequest returns ShutdownAck, runs free -> shutdown_backend, unlinks socket.
    client.shutdown(Duration::from_secs(2)).await.unwrap();
    let status = guard.wait_exit(Duration::from_secs(5));
    assert!(status.success(), "expected exit 0, got {status:?}");
    assert!(!sock_path.exists());

    let events: Vec<String> = fs::read_to_string(&trace)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    let pos_set = events.iter().position(|e| e == "set_threads:3").unwrap();
    let pos_load = events.iter().position(|e| e == "load_begin").unwrap();
    let pos_free = events.iter().position(|e| e == "free").unwrap();
    let pos_shutdown = events.iter().position(|e| e == "shutdown_backend").unwrap();
    assert!(
        pos_set < pos_load,
        "set_threads must precede load: {events:?}"
    );
    assert!(
        pos_free < pos_shutdown,
        "free must precede shutdown_backend: {events:?}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn deep_journal_path_maps_to_private_runtime_dir_and_completes_round_trip() {
    let dir = tempfile::tempdir_in("/var/tmp").unwrap();
    let lib = dir.path().join(lib_filename());
    compile_stub(&lib, &[]);
    let model = dir.path().join("model.gguf");
    fs::write(&model, b"weights").unwrap();

    let deep_journal = dir.path().join("a".repeat(55)).join("b".repeat(55));
    fs::create_dir_all(&deep_journal).unwrap();
    let resolved = resolve_unix_socket_path(&deep_journal).unwrap();
    assert!(resolved.is_fallback_runtime_dir);
    assert!(resolved.path.to_string_lossy().len() <= 107);

    let mut cmd = base_serve_cmd(&deep_journal, &model, &lib, "cpu", "1");
    cmd.env_remove("SOLSTONE_JOURNAL_SOCKET");
    let guard = ChildGuard::new(cmd.spawn().unwrap());

    let mut client = wait_connect(&deep_journal, Duration::from_secs(5)).await;
    wait_ready(&mut client, Duration::from_secs(5)).await;
    let (_, tr) = client
        .transcribe_pcm(1, &[0.5_f32; 4], Duration::from_secs(2))
        .await
        .unwrap();
    assert_eq!(tr.text, "hello world");
    client.shutdown(Duration::from_secs(2)).await.unwrap();
    assert!(guard.wait_exit(Duration::from_secs(5)).success());
    assert!(!resolved.path.exists());
}

#[tokio::test(flavor = "current_thread")]
async fn vulkan_placement_skips_preload_threads_and_rejects_cpu_fallback() {
    let dir = tempfile::tempdir_in("/var/tmp").unwrap();
    let lib = dir.path().join(lib_filename());
    compile_stub(&lib, &[]);
    let model = dir.path().join("model.gguf");
    fs::write(&model, b"weights").unwrap();
    let journal = dir.path().join("j");
    fs::create_dir_all(&journal).unwrap();

    // Reporting "cpu" or "CPU" when --backend vulkan fails closed (nonzero exit).
    for cpu_name in ["cpu", "CPU"] {
        let trace = dir.path().join(format!("trace_{cpu_name}.log"));
        let mut cmd = base_serve_cmd(&journal, &model, &lib, "vulkan", "4");
        cmd.env("STUB_DEVICE", cpu_name)
            .env("STUB_TRACE_FILE", &trace);
        let guard = ChildGuard::new(cmd.spawn().unwrap());
        let status = guard.wait_exit(Duration::from_secs(5));
        assert!(
            !status.success(),
            "vulkan must fail when device is {cpu_name}"
        );
        let log = fs::read_to_string(&trace).unwrap();
        assert!(
            !log.contains("set_threads:"),
            "vulkan must skip pre-load set_threads"
        );
        assert!(log.contains("shutdown_backend"));
    }

    // Reporting "Vulkan0" succeeds cleanly without pre-load set_threads.
    let ok_trace = dir.path().join("trace_ok.log");
    let mut cmd = base_serve_cmd(&journal, &model, &lib, "vulkan", "4");
    cmd.env("STUB_DEVICE", "Vulkan0")
        .env("STUB_TRACE_FILE", &ok_trace);
    let guard = ChildGuard::new(cmd.spawn().unwrap());
    let mut client = wait_connect(&journal, Duration::from_secs(5)).await;
    let health = wait_ready(&mut client, Duration::from_secs(5)).await;
    assert_eq!(health.device, "Vulkan0");
    client.shutdown(Duration::from_secs(2)).await.unwrap();
    assert!(guard.wait_exit(Duration::from_secs(5)).success());
    let log = fs::read_to_string(&ok_trace).unwrap();
    assert!(!log.contains("set_threads:"));
}

#[tokio::test(flavor = "current_thread")]
async fn load_failure_after_set_threads_calls_shutdown_backend_and_shutdown_during_loading_exits_0()
{
    let dir = tempfile::tempdir_in("/var/tmp").unwrap();
    let lib = dir.path().join(lib_filename());
    compile_stub(&lib, &[]);
    let model = dir.path().join("model.gguf");
    fs::write(&model, b"weights").unwrap();
    let journal = dir.path().join("j");
    fs::create_dir_all(&journal).unwrap();

    // Load failure after set_threads cleans up backend.
    let fail_trace = dir.path().join("fail_trace.log");
    let mut cmd = base_serve_cmd(&journal, &model, &lib, "cpu", "2");
    cmd.env("STUB_FAIL_LOAD", "1")
        .env("STUB_TRACE_FILE", &fail_trace);
    let guard = ChildGuard::new(cmd.spawn().unwrap());
    assert!(!guard.wait_exit(Duration::from_secs(5)).success());
    let log = fs::read_to_string(&fail_trace).unwrap();
    assert!(log.contains("set_threads:2"));
    assert!(log.contains("shutdown_backend"));

    // ShutdownRequest sent during a load returns ShutdownAck and exits 0 after cleanup.
    // The load is held until the helper has taken the request.
    let held_trace = dir.path().join("held_trace.log");
    let hold = dir.path().join("hold_load");
    fs::write(&hold, b"").unwrap();
    let socket = resolve_unix_socket_path(&journal).unwrap().path;
    let mut cmd = base_serve_cmd(&journal, &model, &lib, "cpu", "2");
    cmd.env("STUB_LOAD_HOLD_FILE", &hold)
        .env("STUB_TRACE_FILE", &held_trace);
    let guard = ChildGuard::new(cmd.spawn().unwrap());
    let mut client = wait_connect(&journal, Duration::from_secs(5)).await;
    // The socket answers before the worker opens the library, and a shutdown that
    // early rightly finds nothing to clean up.
    wait_until("the load to begin", || {
        fs::read_to_string(&held_trace).is_ok_and(|log| log.contains("load_begin"))
    })
    .await;
    assert_eq!(
        client.health(Duration::from_secs(2)).await.unwrap().status,
        HealthStatus::Loading
    );
    client.shutdown(Duration::from_secs(2)).await.unwrap();
    wait_until("the helper to let go of its socket", || !socket.exists()).await;
    fs::remove_file(&hold).unwrap();
    assert!(guard.wait_exit(Duration::from_secs(5)).success());
    let log = fs::read_to_string(&held_trace).unwrap();
    assert!(log.contains("free"));
    assert!(log.contains("shutdown_backend"));
}

#[tokio::test(flavor = "current_thread")]
async fn deadline_watchdog_exits_124_and_sigterm_shuts_down_cleanly() {
    let dir = tempfile::tempdir_in("/var/tmp").unwrap();
    let lib = dir.path().join(lib_filename());
    compile_stub(&lib, &[]);
    let model = dir.path().join("model.gguf");
    fs::write(&model, b"weights").unwrap();
    let journal = dir.path().join("j");
    fs::create_dir_all(&journal).unwrap();

    // Deadline watchdog fires hard exit 124 and removes socket.
    let mut cmd = base_serve_cmd(&journal, &model, &lib, "cpu", "1");
    cmd.args(["--deadline-ms", "150"])
        .env("STUB_TRANSCRIBE_SLEEP_MS", "3000");
    let guard = ChildGuard::new(cmd.spawn().unwrap());
    let mut client = wait_connect(&journal, Duration::from_secs(5)).await;
    wait_ready(&mut client, Duration::from_secs(5)).await;
    let err = client
        .transcribe_pcm(1, &[0.1_f32; 8], Duration::from_secs(3))
        .await
        .unwrap_err();
    assert!(err.is_retryable());
    let status = guard.wait_exit(Duration::from_secs(5));
    assert_eq!(status.code(), Some(124));
    assert!(!journal.join("health/parakeet.sock").exists());

    // SIGTERM triggers orderly free -> shutdown_backend and exit 0.
    let term_trace = dir.path().join("term_trace.log");
    let mut cmd = base_serve_cmd(&journal, &model, &lib, "cpu", "1");
    cmd.env("STUB_TRACE_FILE", &term_trace);
    let guard = ChildGuard::new(cmd.spawn().unwrap());
    let mut client = wait_connect(&journal, Duration::from_secs(5)).await;
    wait_ready(&mut client, Duration::from_secs(5)).await;
    drop(client);
    let pid = guard.pid();
    let kill_status = Command::new("/bin/kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .unwrap();
    assert!(kill_status.success());
    assert!(guard.wait_exit(Duration::from_secs(5)).success());
    let log = fs::read_to_string(&term_trace).unwrap();
    assert!(log.contains("free"));
    assert!(log.contains("shutdown_backend"));
    assert!(!journal.join("health/parakeet.sock").exists());
}

#[tokio::test(flavor = "current_thread")]
async fn socket_lease_preserves_replaced_inode_refuses_non_socket_and_rejects_unadmitted_peer() {
    let dir = tempfile::tempdir_in("/var/tmp").unwrap();
    let health = dir.path().join("health");
    fs::create_dir_all(&health).unwrap();

    // Non-socket regular file is refused without unlinking it.
    let reg_path = health.join("parakeet.sock");
    fs::write(&reg_path, b"keep-me").unwrap();
    let resolved = ResolvedUnixSocket {
        path: reg_path.clone(),
        is_fallback_runtime_dir: false,
    };
    assert!(UnixSocketLease::bind(&resolved).await.is_err());
    assert_eq!(fs::read(&reg_path).unwrap(), b"keep-me");
    fs::remove_file(&reg_path).unwrap();

    // Replaced socket inode is NOT unlinked when original lease drops.
    let lease = UnixSocketLease::bind(&resolved).await.unwrap();
    let orig_ino = fs::symlink_metadata(&reg_path).unwrap().ino();
    fs::remove_file(&reg_path).unwrap();
    fs::write(&reg_path, b"replacement").unwrap();
    assert_ne!(fs::symlink_metadata(&reg_path).unwrap().ino(), orig_ino);
    drop(lease);
    assert_eq!(fs::read(&reg_path).unwrap(), b"replacement");
    fs::remove_file(&reg_path).unwrap();

    // In-process peer-UID refusal increments refused_peers 0 -> 1 and sends zero reply.
    let lib = dir.path().join(lib_filename());
    compile_stub(&lib, &[]);
    let model = dir.path().join("model.gguf");
    fs::write(&model, b"weights").unwrap();
    let refused = Arc::new(AtomicU64::new(0));
    let refused_srv = Arc::clone(&refused);
    let opts = ServeOptions {
        journal: dir.path().to_path_buf(),
        model: model.clone(),
        backend: BackendKind::Cpu,
        threads: 1,
        max_audio_seconds: 10,
        max_request_bytes: 10 * 16_000 * 4,
        max_output_bytes: 65_536,
        deadline_ms: 2_000,
    };
    let resolved_srv = resolved.clone();
    let server_task = tokio::spawn(async move {
        solstone_core_parakeet_serve::server::serve_unix_with_admission(
            opts,
            lib,
            model,
            resolved_srv,
            Arc::new(|_| false),
            refused_srv,
        )
        .await
    });

    // Wait until socket appears.
    let deadline = Instant::now() + Duration::from_secs(3);
    while !reg_path.exists() && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
    let mut client = connect_resolved_unix(&resolved, Duration::from_secs(2))
        .await
        .unwrap();
    let err = client.health(Duration::from_secs(2)).await.unwrap_err();
    assert!(matches!(err, ClientError::Frame(_) | ClientError::Io(_)));
    let deadline = Instant::now() + Duration::from_secs(2);
    while refused.load(Ordering::Acquire) == 0 && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(refused.load(Ordering::Acquire), 1);
    server_task.abort();
    let _ = server_task.await;
}

/// Each round hands the server a shutdown and a new caller in one turn, so that both
/// are ready when its loop wakes. Whichever it takes first, it has to stop.
#[tokio::test(flavor = "current_thread")]
async fn a_shutdown_that_lands_with_a_new_caller_stops_the_server() {
    const MAX_FRAME: usize = 65_536;

    let dir = tempfile::tempdir_in("/var/tmp").unwrap();
    let lib = dir.path().join(lib_filename());
    compile_stub(&lib, &[]);
    let model = dir.path().join("model.gguf");
    fs::write(&model, b"weights").unwrap();
    fs::create_dir_all(dir.path().join("health")).unwrap();
    let resolved = ResolvedUnixSocket {
        path: dir.path().join("health/parakeet.sock"),
        is_fallback_runtime_dir: false,
    };
    let health = Frame::encode_json(
        MessageKind::HealthRequest,
        &serde_json::json!({}),
        Vec::new(),
    )
    .unwrap();
    let shutdown = Frame::encode_json(
        MessageKind::ShutdownRequest,
        &ShutdownRequest {},
        Vec::new(),
    )
    .unwrap();
    let mut shutdown_bytes = Vec::new();
    write_frame(&mut shutdown_bytes, &shutdown, MAX_FRAME)
        .await
        .unwrap();

    for round in 0..8 {
        let server = tokio::spawn(
            solstone_core_parakeet_serve::server::serve_unix_with_admission(
                ServeOptions {
                    journal: dir.path().to_path_buf(),
                    model: model.clone(),
                    backend: BackendKind::Cpu,
                    threads: 1,
                    max_audio_seconds: 10,
                    max_request_bytes: 10 * 16_000 * 4,
                    max_output_bytes: MAX_FRAME,
                    deadline_ms: 10_000,
                },
                lib.clone(),
                model.clone(),
                resolved.clone(),
                Arc::new(|_| true),
                Arc::new(AtomicU64::new(0)),
            ),
        );
        wait_until("the server to bind its socket", || resolved.path.exists()).await;
        let mut caller = tokio::net::UnixStream::connect(&resolved.path)
            .await
            .unwrap();
        // Once answered, this caller's task waits for its next request.
        loop {
            write_frame(&mut caller, &health, MAX_FRAME).await.unwrap();
            let answer = read_frame(&mut caller, MAX_FRAME).await.unwrap();
            let answer: HealthResponse = answer.decode_header().unwrap();
            if answer.status == HealthStatus::Ready {
                break;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        caller.writable().await.unwrap();

        // No await between these two: the server's loop sees them together.
        assert_eq!(
            caller.try_write(&shutdown_bytes).unwrap(),
            shutdown_bytes.len()
        );
        let _new_caller = std::os::unix::net::UnixStream::connect(&resolved.path).unwrap();

        tokio::time::timeout(Duration::from_secs(5), server)
            .await
            .unwrap_or_else(|_| panic!("round {round}: the server took the request and stayed"))
            .unwrap()
            .unwrap();
    }
}

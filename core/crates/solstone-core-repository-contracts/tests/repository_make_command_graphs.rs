// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(unix)]

include!("support/repository_make_command_graphs.rs");

const SANDBOX_RUNTIME_NAMES: [&str; 3] = [
    "libonnxruntime.so.1.25.0",
    "libonnxruntime.so.1",
    "libonnxruntime.so",
];

fn seed_sandbox_payload(target_dir: &Path) -> PathBuf {
    let payload_dir = target_dir.join("lib/solstone-core-speakers-analyze");
    fs::create_dir_all(&payload_dir).expect("create sandbox processing payload directory");
    for name in SANDBOX_RUNTIME_NAMES {
        fs::write(payload_dir.join(name), []).expect("write sandbox processing runtime fixture");
    }
    payload_dir
}

fn write_sandbox_processing_helpers(target_dir: &Path) {
    let helper_dir = target_dir.join("debug");
    fs::create_dir_all(&helper_dir).expect("create sandbox processing helper directory");
    for (name, schema) in [
        (
            "solstone-core-speakers-analyze",
            "solstone-speaker-analyze-error-v1",
        ),
        ("solstone-core-vad-analyze", "solstone-vad-error-v1"),
    ] {
        write_executable(
            &helper_dir.join(name),
            &format!(
                "#!/bin/sh\nset -eu\nprintf '%s LD=%s DYLD=%s\\n' '{name}' \"${{LD_LIBRARY_PATH-unset}}\" \"${{DYLD_LIBRARY_PATH-unset}}\" >> \"$SOLSTONE_HELPER_ENV_LOG\"\nprintf '%s\\n' '{{\"schema\":\"{schema}\",\"reason\":\"malformed-request\"}}' >&2\nexit 64\n"
            ),
        );
    }
}

fn fixture_make_command(root: &Path, shims: &Path, target: &str) -> Command {
    let mut command = Command::new("make");
    command
        .arg(target)
        .current_dir(root)
        .env("PATH", fixture_path(shims));
    command
}

#[test]
fn spawned_ci_commands_drop_package_metadata_and_keep_build_configuration() {
    let mut command = Command::new("sh");
    command
        .env("CARGO_MANIFEST_DIR", "/runner/package")
        .env("CARGO_MANIFEST_PATH", "/runner/package/Cargo.toml")
        .env("CARGO_MANIFEST_LINKS", "runner-native")
        .env("CARGO_PKG_NAME", "runner-package")
        .env("CARGO_PKG_VERSION_MAJOR", "2")
        .env("CARGO_PKG_VERSION_PRE", "")
        .env("OUT_DIR", "/runner/build/out")
        .env("CARGO_INCREMENTAL", "1")
        .env("CARGO_PROFILE_DEV_DEBUG", "2")
        .env("CARGO_TARGET_DIR", "/caller/target")
        .env("CARGO_HOME", "/caller/cargo")
        .env("ORT_LIB_PATH", "/caller/runtime")
        .env("BINDGEN_EXTRA_CLANG_ARGS", "-I/caller/include")
        .args([
            "-c",
            "test -z \"${CARGO_MANIFEST_DIR+x}${CARGO_MANIFEST_PATH+x}${CARGO_MANIFEST_LINKS+x}\" && \
             test -z \"${CARGO_PKG_NAME+x}${CARGO_PKG_VERSION_MAJOR+x}${CARGO_PKG_VERSION_PRE+x}\" && \
             test -z \"${OUT_DIR+x}\" && \
             test \"$CARGO_INCREMENTAL\" = 0 && \
             test \"$CARGO_PROFILE_DEV_DEBUG\" = 0 && \
             test \"$CARGO_TARGET_DIR\" = /caller/target && \
             test \"$CARGO_HOME\" = /caller/cargo && \
             test \"$ORT_LIB_PATH\" = /caller/runtime && \
             test \"$BINDGEN_EXTRA_CLANG_ARGS\" = -I/caller/include",
        ]);
    solstone_core_repository_contracts::ci::pin_ci_cargo_environment(&mut command);
    assert!(command.status().expect("start environment probe").success());
}

#[test]
fn make_ci_full_never_executes_forbidden_interpreters() {
    // The Cargo shim records the runner launch. Per-entry traversal is owned by
    // the runner and covered by its selector, poison, and command tests.
    assert_gate_never_executes_forbidden_interpreters("ci-full", &["run"]);
}

#[test]
fn make_ci_full_explicit_cloud_selector_invokes_only_cloud_runner_once() {
    let temp = TempDir::new("ci-full-cloud-selector");
    let root = &temp.path;
    let system = if cfg!(target_os = "macos") {
        "Darwin"
    } else {
        "Linux"
    };
    let arch = String::from_utf8(
        Command::new("/usr/bin/uname")
            .arg("-m")
            .output()
            .expect("inspect fixture host architecture")
            .stdout,
    )
    .expect("host architecture is UTF-8");
    write_host_makefile(root, system, arch.trim());

    let shims = root.join("shims");
    let cloud_log = root.join("cloud.log");
    let cargo_log = root.join("cargo.log");
    fs::create_dir(&shims).expect("create cloud-selector shim directory");
    write_executable(
        &shims.join("extro-cloud-ci"),
        "#!/bin/sh\nset -eu\nprintf '%s\\n' \"$*\" >> \"$SOLSTONE_CLOUD_LOG\"\n",
    );
    write_recording_cargo_shim(&shims.join("cargo"));

    let mut command = Command::new("make");
    command
        .arg("ci-full")
        .current_dir(root)
        .env("PATH", fixture_path(&shims))
        .env("SOLSTONE_CLOUD_LOG", &cloud_log)
        .env("SOLSTONE_CI_CARGO_LOG", &cargo_log);
    isolate_local_ci_fixture(&mut command);
    command.env("SOLSTONE_CI_CLOUD", "1");
    let output = command
        .output()
        .expect("run explicit cloud-selector fixture");
    assert!(
        output.status.success(),
        "make ci-full explicit cloud selector failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let canonical_root = fs::canonicalize(root).expect("canonical fixture root");
    assert_eq!(
        fs::read_to_string(&cloud_log).expect("cloud runner invocation log"),
        format!("run --source {}\n", canonical_root.display())
    );
    assert!(!cargo_log.exists(), "explicit cloud selector invoked Cargo");
}

#[test]
fn make_ci_full_windows_invokes_only_windows_runner_once() {
    let temp = TempDir::new("ci-full-windows-selector");
    let root = &temp.path;
    let system = if cfg!(target_os = "macos") {
        "Darwin"
    } else {
        "Linux"
    };
    let arch = String::from_utf8(
        Command::new("/usr/bin/uname")
            .arg("-m")
            .output()
            .expect("inspect fixture host architecture")
            .stdout,
    )
    .expect("host architecture is UTF-8");
    write_host_makefile(root, system, arch.trim());

    let shims = root.join("shims");
    let windows_log = root.join("windows.log");
    fs::create_dir(&shims).expect("create Windows-selector shim directory");
    write_executable(
        &shims.join("extro-windows-ci"),
        "#!/bin/sh\nset -eu\nprintf '%s\\n' \"$*\" >> \"$SOLSTONE_WINDOWS_LOG\"\n",
    );

    let mut command = Command::new("make");
    command
        .arg("ci-full-windows")
        .current_dir(root)
        .env("PATH", fixture_path(&shims))
        .env("SOLSTONE_WINDOWS_LOG", &windows_log)
        .env_remove("HOPPER_LID");
    let output = command.output().expect("run Windows-selector fixture");
    assert!(
        output.status.success(),
        "make ci-full-windows failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let canonical_root = fs::canonicalize(root).expect("canonical fixture root");
    assert_eq!(
        fs::read_to_string(&windows_log).expect("Windows runner invocation log"),
        format!("run --source {}\n", canonical_root.display())
    );
}

#[test]
fn make_clean_reclaims_default_and_configured_cargo_targets() {
    let temp = TempDir::new("make-clean-cargo-targets");
    let root = &temp.path;
    let system = if cfg!(target_os = "macos") {
        "Darwin"
    } else {
        "Linux"
    };
    let arch = String::from_utf8(
        Command::new("/usr/bin/uname")
            .arg("-m")
            .output()
            .expect("inspect fixture host architecture")
            .stdout,
    )
    .expect("host architecture is UTF-8");
    write_host_makefile(root, system, arch.trim());

    let default_target = root.join("core/target");
    fs::create_dir_all(&default_target).expect("create default Cargo target fixture");
    fs::write(default_target.join("sentinel"), b"default").expect("seed default target fixture");
    let default_clean = Command::new("make")
        .arg("clean")
        .env_remove("CARGO_TARGET_DIR")
        .current_dir(root)
        .output()
        .expect("run make clean for default Cargo target");
    assert!(
        default_clean.status.success(),
        "make clean failed for default Cargo target: {}",
        String::from_utf8_lossy(&default_clean.stderr)
    );
    assert!(
        !default_target.exists(),
        "make clean left the default core/target directory behind"
    );

    let configured_target = root.join("private-cargo-target");
    fs::create_dir_all(&configured_target).expect("create configured Cargo target fixture");
    fs::write(configured_target.join("sentinel"), b"configured")
        .expect("seed configured target fixture");
    let configured_clean = Command::new("make")
        .arg("clean")
        .env("CARGO_TARGET_DIR", &configured_target)
        .current_dir(root)
        .output()
        .expect("run make clean for configured Cargo target");
    assert!(
        configured_clean.status.success(),
        "make clean failed for configured Cargo target: {}",
        String::from_utf8_lossy(&configured_clean.stderr)
    );
    assert!(
        !configured_target.exists(),
        "make clean left the configured Cargo target directory behind"
    );
}

#[test]
fn ci_entrypoints_override_hostile_cargo_disk_settings() {
    #[derive(Clone, Copy, Debug)]
    enum OverrideChannel {
        Environment,
        EnvironmentWins,
        CommandLine,
        Makeflags,
    }

    for gate in ["ci", "ci-full", "ci-full-prep", "ci-full-prep-cargo"] {
        for channel in [
            OverrideChannel::Environment,
            OverrideChannel::EnvironmentWins,
            OverrideChannel::CommandLine,
            OverrideChannel::Makeflags,
        ] {
            let temp = TempDir::new("ci-cargo-disk-settings");
            let root = &temp.path;
            let system = if cfg!(target_os = "macos") {
                "Darwin"
            } else {
                "Linux"
            };
            let arch = String::from_utf8(
                Command::new("/usr/bin/uname")
                    .arg("-m")
                    .output()
                    .expect("inspect fixture host architecture")
                    .stdout,
            )
            .expect("host architecture is UTF-8");
            write_host_makefile(root, system, arch.trim());
            let runtime_target = if cfg!(target_os = "macos") {
                "macos-arm64"
            } else if matches!(arch.trim(), "aarch64" | "arm64") {
                "linux-aarch64"
            } else {
                "linux-x86_64"
            };
            let onnx_names = if cfg!(target_os = "macos") {
                ["libonnxruntime.1.25.0.dylib", "libonnxruntime.dylib"].as_slice()
            } else {
                [
                    "libonnxruntime.so.1.25.0",
                    "libonnxruntime.so.1",
                    "libonnxruntime.so",
                ]
                .as_slice()
            };
            seed_runtime(root, runtime_target, onnx_names, &[]);
            let pdf_name = if cfg!(target_os = "macos") {
                "libpdfium.dylib"
            } else {
                "libpdfium.so"
            };
            let pdf_dir = root.join("target/pdfium-runtime-link").join(runtime_target);
            fs::create_dir_all(&pdf_dir).expect("create PDF runtime fixture directory");
            fs::write(pdf_dir.join(pdf_name), []).expect("write PDF runtime fixture");

            let shims = root.join("shims");
            let target = root.join("private-cargo-target");
            let cargo_log = target.join("cargo.log");
            let environment_log = target.join("cargo.env");
            fs::create_dir(&shims).expect("create Cargo shim directory");
            fs::create_dir(&target).expect("create configured Cargo target");
            write_recording_cargo_shim(&shims.join("cargo"));

            let mut command = Command::new("make");
            command
                .arg(gate)
                .current_dir(root)
                .env("PATH", fixture_path(&shims))
                .env("CARGO_TARGET_DIR", &target)
                .env("SOLSTONE_CI_CARGO_LOG", &cargo_log)
                .env("SOLSTONE_CI_CARGO_ENV_LOG", &environment_log);
            seed_and_isolate_local_ci_fixture(&mut command);
            match channel {
                OverrideChannel::Environment => {
                    command
                        .env("CARGO_INCREMENTAL", "1")
                        .env("CARGO_PROFILE_DEV_DEBUG", "2");
                }
                OverrideChannel::EnvironmentWins => {
                    command
                        .arg("-e")
                        .env("CARGO_INCREMENTAL", "1")
                        .env("CARGO_PROFILE_DEV_DEBUG", "2");
                }
                OverrideChannel::CommandLine => {
                    command.args(["CARGO_INCREMENTAL=1", "CARGO_PROFILE_DEV_DEBUG=2"]);
                }
                OverrideChannel::Makeflags => {
                    command.env("MAKEFLAGS", "CARGO_INCREMENTAL=1 CARGO_PROFILE_DEV_DEBUG=2");
                }
            }
            let output = command.output().expect("run disk-lean CI fixture");
            assert!(
                output.status.success(),
                "make {gate} failed under {channel:?} Cargo settings:\nstdout:\n{}\nstderr:\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );

            // Every invocation runs disk-lean in the configured target. The
            // screen OCR helper has its own lockfile and may build in its own
            // subtree of that target, as the release producer does.
            let expected = format!("0|0|{}", target.display());
            let helper_expected = format!("0|0|{}", target.join("screen-ocr-helper").display());
            let i18n_expected = format!("0|0|{}", target.join("i18n-catalog").display());
            let invocations = fs::read_to_string(&cargo_log)
                .expect("CI entry point must record its Cargo invocations");
            let observed = fs::read_to_string(&environment_log)
                .expect("CI entry point must execute a Cargo-backed command");
            assert!(
                observed.lines().next().is_some(),
                "make {gate} under {channel:?} did not record a Cargo invocation"
            );
            assert_eq!(
                invocations.lines().count(),
                observed.lines().count(),
                "make {gate} under {channel:?} recorded mismatched Cargo logs"
            );
            assert!(
                invocations
                    .lines()
                    .zip(observed.lines())
                    .all(|(invocation, line)| {
                        line == expected
                            || (invocation
                                .contains("--manifest-path core/screen-ocr-helper/Cargo.toml")
                                && line == helper_expected)
                            || (invocation.contains("--manifest-path tools/i18n/Cargo.toml")
                                && line == i18n_expected)
                    }),
                "make {gate} under {channel:?} leaked hostile Cargo settings or lost the configured target:\n{observed}"
            );
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn msrv_target_is_owned_and_reclaimed_on_success_and_failure() {
    for cargo_exit in [0, 23] {
        let temp = TempDir::new("msrv-owned-target");
        let root = &temp.path;
        write_host_makefile(root, "Linux", "x86_64");
        let shims = root.join("shims");
        fs::create_dir(&shims).expect("create shim fixture directory");
        write_executable(
            &shims.join("rustup"),
            "#!/bin/sh\nprintf '%s\\n' '1.95.0-x86_64-unknown-linux-gnu'\n",
        );
        write_executable(
            &shims.join("cargo"),
            "#!/bin/sh\nset -eu\nprintf '%s\\n' \"$CARGO_TARGET_DIR\" > \"$SOLSTONE_MSRV_TARGET_LOG\"\nmkdir -p \"$CARGO_TARGET_DIR\"\nprintf '%s' owned > \"$CARGO_TARGET_DIR/owned-sentinel\"\nexit \"$SOLSTONE_CARGO_EXIT\"\n",
        );

        let configured_target = root.join("private-cargo-target");
        fs::create_dir(&configured_target).expect("create configured Cargo target");
        let unrelated = configured_target.join("unrelated-sentinel");
        fs::write(&unrelated, b"preserve me").expect("write unrelated target sentinel");
        let target_log = root.join("msrv-target.log");
        let output = Command::new("make")
            .arg("check-rust-msrv")
            .current_dir(root)
            .env("PATH", fixture_path(&shims))
            .env("CARGO_TARGET_DIR", &configured_target)
            .env("SOLSTONE_CARGO_EXIT", cargo_exit.to_string())
            .env("SOLSTONE_MSRV_TARGET_LOG", &target_log)
            .output()
            .expect("run isolated MSRV fixture");
        assert_eq!(
            output.status.success(),
            cargo_exit == 0,
            "MSRV gate changed Cargo's status:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        let owned_target = PathBuf::from(
            fs::read_to_string(&target_log)
                .expect("read isolated MSRV target")
                .trim(),
        );
        assert!(owned_target.starts_with(&configured_target));
        assert!(
            owned_target
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("ci-msrv-1.95.0-"))
        );
        assert!(
            !owned_target.exists(),
            "isolated MSRV target survived after Cargo exited"
        );
        assert_eq!(
            fs::read(&unrelated).expect("read unrelated target sentinel"),
            b"preserve me"
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn msrv_target_is_retained_while_a_descendant_still_uses_it() {
    let temp = TempDir::new("msrv-live-descendant");
    let root = &temp.path;
    write_host_makefile(root, "Linux", "x86_64");
    let shims = root.join("shims");
    fs::create_dir(&shims).expect("create shim fixture directory");
    write_executable(
        &shims.join("rustup"),
        "#!/bin/sh\nprintf '%s\\n' '1.95.0-x86_64-unknown-linux-gnu'\n",
    );
    write_executable(
        &shims.join("cargo"),
        "#!/bin/sh\nset -eu\nprintf '%s\\n' \"$CARGO_TARGET_DIR\" > \"$SOLSTONE_MSRV_TARGET_LOG\"\nmkdir -p \"$CARGO_TARGET_DIR\"\n/bin/sh -c 'printf \"%s\\n\" \"$$\" > \"$1\"; : > \"$2\"; exec /bin/sleep 600' child \"$SOLSTONE_CHILD_PID_LOG\" \"$SOLSTONE_CHILD_READY\" </dev/null >/dev/null 2>&1 &\nwhile [ ! -e \"$SOLSTONE_CHILD_READY\" ]; do /bin/sleep 0.01; done\nexit 23\n",
    );

    let configured_target = root.join("private-cargo-target");
    let target_log = root.join("msrv-target.log");
    let child_pid_log = root.join("child.pid");
    let child_ready = root.join("child.ready");
    let output = Command::new("make")
        .arg("check-rust-msrv")
        .current_dir(root)
        .env("PATH", fixture_path(&shims))
        .env("CARGO_TARGET_DIR", &configured_target)
        .env("SOLSTONE_MSRV_TARGET_LOG", &target_log)
        .env("SOLSTONE_CHILD_PID_LOG", &child_pid_log)
        .env("SOLSTONE_CHILD_READY", &child_ready)
        .output()
        .expect("run live-descendant MSRV fixture");
    assert!(!output.status.success(), "failing Cargo status was masked");
    let owned_target = PathBuf::from(
        fs::read_to_string(&target_log)
            .expect("read isolated MSRV target")
            .trim(),
    );
    assert!(
        owned_target.exists(),
        "MSRV target was removed while a child process used it"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("MSRV target retained"),
        "retention diagnostic was absent: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let child_pid = fs::read_to_string(&child_pid_log).expect("read child PID");
    let kill = Command::new("/bin/kill")
        .arg(child_pid.trim())
        .status()
        .expect("terminate exact fixture child");
    assert!(kill.success(), "failed to terminate exact fixture child");
    fs::remove_dir_all(&owned_target).expect("remove retained fixture target after child exit");
}

#[test]
fn native_macos_gate_records_the_full_workspace_test_compile() {
    for arch in ["arm64", "aarch64"] {
        for prior_dyld in [None, Some("prior-dyld")] {
            let temp = TempDir::new("native-macos-gate");
            write_host_makefile(&temp.path, "Darwin", arch);
            let shims = temp.path.join("shims");
            fs::create_dir(&shims).expect("create shims");
            write_native_cargo_shim(&shims.join("cargo"));
            let argv_log = temp.path.join("cargo.argv");
            let env_log = temp.path.join("cargo.env");
            let link_dir = seed_runtime(
                &temp.path,
                "macos-arm64",
                &["libonnxruntime.1.25.0.dylib", "libonnxruntime.dylib"],
                &[],
            );
            let mut command = Command::new("make");
            command
                .arg("check-rust-macos")
                .current_dir(&temp.path)
                .env("PATH", fixture_path(&shims))
                .env("SOLSTONE_CARGO_ARGV", &argv_log)
                .env("SOLSTONE_CARGO_ENV", &env_log);
            if let Some(value) = prior_dyld {
                // macOS strips inherited DYLD_* before /usr/bin/make starts;
                // the supported preservation seam is an explicit Make value.
                command.arg(format!("DYLD_LIBRARY_PATH={value}"));
            } else {
                command.env_remove("DYLD_LIBRARY_PATH");
            }
            let output = command.output().expect("run simulated native macOS gate");
            assert!(
                output.status.success(),
                "simulated macOS gate failed for {arch}:\nstdout:\n{}\nstderr:\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(
                nul_argv(&argv_log),
                [
                    "test",
                    "--manifest-path",
                    "core/Cargo.toml",
                    "--workspace",
                    "--all-targets",
                    "--no-run",
                    "--locked",
                    "test",
                    "--manifest-path",
                    "core/Cargo.toml",
                    "-p",
                    "solstone-core-sol-link",
                    "--features",
                    "full-tests,test-hooks",
                    "--lib",
                    "--bins",
                    "--no-run",
                    "--locked",
                    "test",
                    "--manifest-path",
                    "core/Cargo.toml",
                    "-p",
                    "solstone-core-convey-body",
                    "--features",
                    "full-tests",
                    "--lib",
                    "--bins",
                    "--no-run",
                    "--locked",
                    "test",
                    "--manifest-path",
                    "core/Cargo.toml",
                    "-p",
                    "solstone-core-facets",
                    "--features",
                    "full-tests",
                    "--lib",
                    "--bins",
                    "--no-run",
                    "--locked",
                    "test",
                    "--manifest-path",
                    "core/Cargo.toml",
                    "-p",
                    "solstone-core-describe",
                    "--features",
                    "full-tests",
                    "--lib",
                    "--bins",
                    "--no-run",
                    "--locked",
                    "test",
                    "--manifest-path",
                    "core/Cargo.toml",
                    "-p",
                    "solstone-core-speakers-analyze",
                    "-p",
                    "solstone-core-speakers-onnx",
                    "-p",
                    "solstone-core-vad-analyze",
                    "--features",
                    "full-tests",
                    "--all-targets",
                    "--no-run",
                    "--locked",
                ]
            );
            let recorded_env = fs::read_to_string(&env_log).expect("read Cargo env log");
            assert!(recorded_env.contains("ORT_PREFER_DYNAMIC_LINK=true"));
            let canonical_link_dir = fs::canonicalize(&link_dir).expect("canonical runtime dir");
            assert!(
                recorded_env.contains(&format!("ORT_LIB_PATH={}", canonical_link_dir.display()))
            );
            let expected_dyld = prior_dyld.map_or_else(
                || canonical_link_dir.display().to_string(),
                |prior| format!("{}:{prior}", canonical_link_dir.display()),
            );
            assert!(
                recorded_env.contains(&format!("DYLD_LIBRARY_PATH={expected_dyld}")),
                "DYLD loader path was not composed correctly:\n{recorded_env}"
            );
        }
    }
}

#[test]
fn full_clippy_runs_every_classified_scope_and_aggregates_failure() {
    let temp = TempDir::new("classified-full-clippy-aggregation");
    let system = if cfg!(target_os = "macos") {
        "Darwin"
    } else {
        "Linux"
    };
    let arch = String::from_utf8(
        Command::new("/usr/bin/uname")
            .arg("-m")
            .output()
            .expect("inspect fixture host architecture")
            .stdout,
    )
    .expect("host architecture is UTF-8");
    write_host_makefile(&temp.path, system, arch.trim());
    let shims = temp.path.join("shims");
    fs::create_dir(&shims).expect("create Clippy shim directory");
    write_executable(
        &shims.join("cargo"),
        "#!/bin/sh\nset -eu\ncase \"$*\" in\n  *' classified') printf '%s\\n' 'solstone-core-sol-link full-tests,test-hooks none' 'solstone-core-facets full-tests none'; exit 0 ;;\nesac\nprintf '%s\\n' \"$*\" >> \"$SOLSTONE_CLIPPY_LOG\"\ncase \"$*\" in\n  *'solstone-core-sol-link/full-tests'*) exit 24 ;;\n  *'--workspace'*) exit 23 ;;\nesac\n",
    );
    let log = temp.path.join("clippy.log");
    let output = Command::new("make")
        .arg("check-rust-clippy-full")
        .current_dir(&temp.path)
        .env("PATH", fixture_path(&shims))
        .env("SOLSTONE_CLIPPY_LOG", &log)
        .output()
        .expect("run classified full Clippy fixture");
    assert!(
        !output.status.success(),
        "aggregate Clippy masked child failures"
    );
    let calls = fs::read_to_string(log).expect("read classified Clippy calls");
    let calls = calls.lines().collect::<Vec<_>>();
    assert_eq!(
        calls.len(),
        3,
        "full Clippy stopped before all scopes: {calls:?}"
    );
    assert!(calls[0].contains("--workspace") && !calls[0].contains("--features"));
    let classified = calls[1];
    assert!(
        classified.contains("--workspace")
            && classified.contains("--all-targets")
            && classified.contains("-D warnings"),
        "classified Clippy is not one all-target workspace pass: {classified}"
    );
    for scope in [
        "solstone-core-sol-link/full-tests",
        "solstone-core-sol-link/test-hooks",
        "solstone-core-facets/full-tests",
    ] {
        assert!(
            classified.contains(scope),
            "classified Clippy omitted {scope}: {classified}"
        );
    }
    let native = calls[2];
    for package in [
        "solstone-core-speakers-analyze",
        "solstone-core-speakers-onnx",
        "solstone-core-vad-analyze",
    ] {
        assert!(
            native.contains(&format!("-p {package}")),
            "native full Clippy omitted {package}: {native}"
        );
    }
    assert!(
        native.contains("--features full-tests")
            && native.contains("--all-targets")
            && native.contains("-D warnings")
    );
}

#[test]
fn native_macos_gate_ignores_make_control_plane_overrides() {
    let temp = TempDir::new("native-macos-immutable");
    write_host_makefile(&temp.path, "Darwin", "arm64");
    let shims = temp.path.join("shims");
    fs::create_dir(&shims).expect("create shims");
    write_native_cargo_shim(&shims.join("cargo"));
    let argv_log = temp.path.join("cargo.argv");
    let env_log = temp.path.join("cargo.env");
    let link_dir = seed_runtime(
        &temp.path,
        "macos-arm64",
        &["libonnxruntime.1.25.0.dylib", "libonnxruntime.dylib"],
        &[],
    );
    let output = Command::new("make")
        .arg("check-rust-macos")
        .args([
            "SHELL=/bin/false",
            ".SHELLFLAGS=-n",
            "HOST_SYSTEM=Linux",
            "HOST_ARCH=x86_64",
            "CURDIR=/tmp/solstone-redirected",
            "REPO_ROOT=/tmp/solstone-redirected",
            "ONNX_RUNTIME_HOST_TARGET=linux-x86_64",
            "ONNX_RUNTIME_HOST_DIGEST=attacker-chosen",
            "ONNX_RUNTIME_HOST_LINK_DIR=/tmp/solstone-redirected",
        ])
        .current_dir(&temp.path)
        .env("PATH", fixture_path(&shims))
        .env("SOLSTONE_CARGO_ARGV", &argv_log)
        .env("SOLSTONE_CARGO_ENV", &env_log)
        .output()
        .expect("run immutable macOS gate fixture");
    assert!(
        output.status.success(),
        "Make control-plane override changed the gate:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        nul_argv(&argv_log).first().map(String::as_str),
        Some("test")
    );
    let recorded_env = fs::read_to_string(env_log).expect("read immutable gate environment");
    assert!(recorded_env.contains(&format!(
        "ORT_LIB_PATH={}",
        fs::canonicalize(link_dir)
            .expect("canonical runtime path")
            .display()
    )));
    assert!(!recorded_env.contains("solstone-redirected"));
}

#[test]
fn pdf_runtime_mapping_ignores_make_control_plane_overrides() {
    for (system, arch, expected_target, expected_library) in [
        ("Linux", "x86_64", "linux-x86_64", "libpdfium.so"),
        ("Linux", "aarch64", "linux-aarch64", "libpdfium.so"),
        ("Darwin", "arm64", "macos-arm64", "libpdfium.dylib"),
    ] {
        let temp = TempDir::new("pdf-runtime-immutable");
        write_host_makefile(&temp.path, system, arch);
        let makefile_path = temp.path.join("Makefile");
        let mut makefile = fs::read_to_string(&makefile_path).expect("read fixture Makefile");
        makefile.push_str(
            "\nprint-pdf-runtime-contract:\n\t@printf '%s|%s|%s\\n' \"$(PDF_RUNTIME_HOST_TARGET)\" \"$(PDF_RUNTIME_HOST_LIBRARY)\" \"$(PDF_RUNTIME_HOST_LINK_DIR)\"\n",
        );
        fs::write(&makefile_path, makefile).expect("extend fixture Makefile");

        let output = Command::new("make")
            .args(["--no-print-directory", "print-pdf-runtime-contract"])
            .args([
                "HOST_SYSTEM=Plan9",
                "HOST_ARCH=mips",
                "REPO_ROOT=/tmp/solstone-redirected",
                "PDF_RUNTIME_HOST_TARGET=forced",
                "PDF_RUNTIME_HOST_LIBRARY=forced.bin",
                "PDF_RUNTIME_HOST_LINK_DIR=/tmp/solstone-redirected",
            ])
            .current_dir(&temp.path)
            .output()
            .expect("print immutable PDF runtime mapping");
        assert!(output.status.success());
        let expected_dir = fs::canonicalize(&temp.path)
            .expect("canonical fixture root")
            .join("target/pdfium-runtime-link")
            .join(expected_target);
        assert_eq!(
            String::from_utf8(output.stdout)
                .expect("mapping output is UTF-8")
                .trim(),
            format!(
                "{expected_target}|{expected_library}|{}",
                expected_dir.display()
            )
        );
    }
}

#[test]
fn unsupported_pdf_host_fails_before_staging() {
    let temp = TempDir::new("unsupported-pdf-host");
    write_host_makefile(&temp.path, "Plan9", "mips");
    let shims = temp.path.join("shims");
    fs::create_dir(&shims).expect("create shims");
    write_forbidden_shim(&shims.join("python3"));
    let sentinel = temp.path.join("python-sentinel");

    let output = Command::new("make")
        .arg("check-rust-pdf-stage")
        .current_dir(&temp.path)
        .env("PATH", fixture_path(&shims))
        .env("SOLSTONE_CI_SENTINEL", &sentinel)
        .output()
        .expect("run unsupported PDF host gate");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Plan9/mips"));
    assert!(
        !sentinel.exists(),
        "unsupported PDF host invoked the staging interpreter"
    );
}

#[test]
fn macos_gate_rejects_each_missing_or_corrupt_runtime_before_cargo() {
    let names = ["libonnxruntime.1.25.0.dylib", "libonnxruntime.dylib"];
    for victim in names {
        for state in ["missing", "corrupt"] {
            let temp = TempDir::new("macos-runtime-negative");
            write_host_makefile(&temp.path, "Darwin", "arm64");
            let shims = temp.path.join("shims");
            fs::create_dir(&shims).expect("create shims");
            write_native_cargo_shim(&shims.join("cargo"));
            let link_dir = seed_runtime(&temp.path, "macos-arm64", &names, &[]);
            if state == "missing" {
                fs::remove_file(link_dir.join(victim)).expect("remove runtime fixture");
            } else {
                fs::write(link_dir.join(victim), b"corrupt").expect("corrupt runtime fixture");
            }
            let argv_log = temp.path.join("cargo.argv");
            let output = Command::new("make")
                .arg("check-rust-macos")
                .current_dir(&temp.path)
                .env("PATH", fixture_path(&shims))
                .env("SOLSTONE_CARGO_ARGV", &argv_log)
                .env("SOLSTONE_CARGO_ENV", temp.path.join("cargo.env"))
                .output()
                .expect("run macOS runtime negative");
            assert!(!output.status.success(), "{victim} {state} must fail");
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(
                stderr.contains(victim),
                "diagnostic omitted {victim}: {stderr}"
            );
            assert!(stderr.contains("make check-rust-onnx-stage"));
            assert!(!argv_log.exists(), "Cargo ran with {victim} {state}");
        }
    }
}

#[test]
fn onnx_stage_is_a_noop_when_every_pinned_link_is_healthy() {
    let temp = TempDir::new("onnx-stage-healthy");
    write_host_makefile(&temp.path, "Linux", "x86_64");
    let shims = temp.path.join("shims");
    fs::create_dir(&shims).expect("create shims");
    let python_sentinel = temp.path.join("python-ran");
    write_executable(
        &shims.join("python3"),
        "#!/bin/sh\n: > \"$SOLSTONE_PYTHON_SENTINEL\"\nexit 97\n",
    );
    seed_runtime(
        &temp.path,
        "linux-x86_64",
        &[
            "libonnxruntime.so.1.25.0",
            "libonnxruntime.so.1",
            "libonnxruntime.so",
        ],
        &[],
    );
    let output = Command::new("make")
        .arg("check-rust-onnx-stage")
        .current_dir(&temp.path)
        .env("PATH", fixture_path(&shims))
        .env("SOLSTONE_PYTHON_SENTINEL", &python_sentinel)
        .output()
        .expect("run healthy stage validator");
    assert!(
        output.status.success(),
        "healthy stage validation failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!python_sentinel.exists(), "healthy staging invoked Python");
}

#[test]
fn onnx_stage_repairs_then_independently_validates_every_link() {
    for (victim, post_state) in [
        ("libonnxruntime.so.1.25.0", "missing"),
        ("libonnxruntime.so.1", "corrupt"),
        ("libonnxruntime.so", "missing"),
    ] {
        let temp = TempDir::new("onnx-stage-postcondition");
        write_host_makefile(&temp.path, "Linux", "x86_64");
        let shims = temp.path.join("shims");
        fs::create_dir(&shims).expect("create shims");
        let acquire_log = temp.path.join("acquire.log");
        write_acquire_shim(
            &shims.join("cargo"),
            &format!(
                "    dir=target/speakers-analyze-runtime-link/linux-x86_64\n    mkdir -p \"$dir\"\n    : > \"$dir/libonnxruntime.so.1.25.0\"\n    : > \"$dir/libonnxruntime.so.1\"\n    : > \"$dir/libonnxruntime.so\"\n    {}\n    exit 0\n",
                if post_state == "missing" {
                    format!("rm -f \"$dir/{victim}\"")
                } else {
                    format!("printf corrupt > \"$dir/{victim}\"")
                }
            ),
        );
        let output = Command::new("make")
            .arg("check-rust-onnx-stage")
            .current_dir(&temp.path)
            .env("PATH", fixture_path(&shims))
            .env("SOLSTONE_ACQUIRE_LOG", &acquire_log)
            .output()
            .expect("run staging postcondition negative");
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(victim),
            "postvalidation omitted {victim}: {stderr}"
        );
        assert!(stderr.contains("make check-rust-onnx-stage"));
        let acquire_argv = nul_argv(&acquire_log);
        assert_eq!(
            acquire_argv.iter().filter(|arg| *arg == "--target").count(),
            1,
            "repair must invoke acquire onnx exactly once"
        );
        assert!(
            acquire_argv
                .windows(2)
                .any(|pair| pair == ["--target", "linux-x86_64"])
        );
    }
}

#[test]
fn onnx_stage_preserves_a_failed_staging_status_even_if_files_were_repaired() {
    let temp = TempDir::new("onnx-stage-failed-repair");
    write_host_makefile(&temp.path, "Linux", "x86_64");
    let shims = temp.path.join("shims");
    fs::create_dir(&shims).expect("create shims");
    write_acquire_shim(
        &shims.join("cargo"),
        "    dir=target/speakers-analyze-runtime-link/linux-x86_64\n    mkdir -p \"$dir\"\n    : > \"$dir/libonnxruntime.so.1.25.0\"\n    : > \"$dir/libonnxruntime.so.1\"\n    : > \"$dir/libonnxruntime.so\"\n    exit 23\n",
    );
    let output = Command::new("make")
        .arg("check-rust-onnx-stage")
        .current_dir(&temp.path)
        .env("PATH", fixture_path(&shims))
        .output()
        .expect("run failed staging fixture");
    assert!(
        !output.status.success(),
        "failed staging process was masked"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("failed to stage the pinned host ONNX Runtime")
    );
}

#[test]
fn sandbox_processing_build_uses_the_effective_target_and_replaces_the_payload() {
    for configured_target in [false, true] {
        let temp = TempDir::new("sandbox-processing-build");
        write_host_makefile(&temp.path, "Linux", "x86_64");
        let shims = temp.path.join("shims");
        fs::create_dir(&shims).expect("create Cargo shim directory");
        write_native_cargo_shim(&shims.join("cargo"));
        let source_dir = seed_runtime(&temp.path, "linux-x86_64", &SANDBOX_RUNTIME_NAMES, &[]);
        for name in SANDBOX_RUNTIME_NAMES.iter().skip(1) {
            fs::remove_file(source_dir.join(name)).expect("remove source runtime copy");
            std::os::unix::fs::symlink(SANDBOX_RUNTIME_NAMES[0], source_dir.join(name))
                .expect("create source runtime link");
        }

        let target_dir = if configured_target {
            temp.path.join("private-cargo-target")
        } else {
            temp.path.join("core/target")
        };
        let stale_dir = target_dir.join("lib/solstone-core-speakers-analyze");
        fs::create_dir_all(&stale_dir).expect("create stale runtime payload directory");
        fs::write(stale_dir.join("stale"), b"stale").expect("write stale runtime payload entry");
        let argv_log = temp.path.join("cargo.argv");
        let env_log = temp.path.join("cargo.env");
        let mut command = fixture_make_command(&temp.path, &shims, "build-sandbox-processing");
        command
            .env("SOLSTONE_CARGO_ARGV", &argv_log)
            .env("SOLSTONE_CARGO_ENV", &env_log);
        if configured_target {
            command.env("CARGO_TARGET_DIR", &target_dir);
        } else {
            command.env_remove("CARGO_TARGET_DIR");
        }
        let output = command
            .output()
            .expect("run sandbox processing build fixture");
        assert!(
            output.status.success(),
            "sandbox processing build failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        let argv = nul_argv(&argv_log);
        assert_eq!(argv.first().map(String::as_str), Some("build"));
        assert!(
            argv.windows(2)
                .any(|pair| { pair == ["-p", "solstone-core-speakers-analyze"] })
        );
        assert!(
            argv.windows(2)
                .any(|pair| pair == ["-p", "solstone-core-vad-analyze"])
        );
        let recorded_env = fs::read_to_string(&env_log).expect("read Cargo environment");
        assert!(recorded_env.contains("ORT_PREFER_DYNAMIC_LINK=true"));
        assert!(recorded_env.contains(&format!(
            "ORT_LIB_PATH={}",
            fs::canonicalize(&source_dir)
                .expect("canonical source runtime directory")
                .display()
        )));

        let payload_dir = target_dir.join("lib/solstone-core-speakers-analyze");
        assert!(!payload_dir.join("stale").exists());
        for name in SANDBOX_RUNTIME_NAMES {
            assert!(payload_dir.join(name).is_file());
            assert!(
                !fs::symlink_metadata(payload_dir.join(name))
                    .expect("inspect final runtime entry")
                    .file_type()
                    .is_symlink(),
                "final runtime entry {name} must be a regular file"
            );
        }
        for name in SANDBOX_RUNTIME_NAMES.iter().skip(1) {
            assert!(
                fs::symlink_metadata(source_dir.join(name))
                    .expect("inspect source runtime entry")
                    .file_type()
                    .is_symlink(),
                "source stage link {name} must remain accepted"
            );
        }
    }
}

#[test]
fn sandbox_processing_build_self_stages_missing_source_then_builds() {
    let temp = TempDir::new("sandbox-processing-self-staging");
    write_host_makefile(&temp.path, "Linux", "x86_64");
    let shims = temp.path.join("shims");
    fs::create_dir(&shims).expect("create Cargo shim directory");
    write_acquire_and_build_cargo_shim(
        &shims.join("cargo"),
        "    dir=target/speakers-analyze-runtime-link/linux-x86_64\n    mkdir -p \"$dir\"\n    : > \"$dir/libonnxruntime.so.1.25.0\"\n    : > \"$dir/libonnxruntime.so.1\"\n    : > \"$dir/libonnxruntime.so\"",
    );
    let acquire_log = temp.path.join("acquire.log");
    let argv_log = temp.path.join("cargo.argv");
    let env_log = temp.path.join("cargo.env");
    let output = fixture_make_command(&temp.path, &shims, "build-sandbox-processing")
        .env("SOLSTONE_ACQUIRE_LOG", &acquire_log)
        .env("SOLSTONE_CARGO_ARGV", &argv_log)
        .env("SOLSTONE_CARGO_ENV", &env_log)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .expect("run sandbox processing self-staging build");
    assert!(
        output.status.success(),
        "sandbox processing self-staging build failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let acquire_argv = nul_argv(&acquire_log);
    assert_eq!(
        acquire_argv.iter().filter(|arg| *arg == "--target").count(),
        1,
        "self-staging must invoke acquire onnx exactly once"
    );
    assert!(
        acquire_argv
            .windows(2)
            .any(|pair| pair == ["--target", "linux-x86_64"])
    );

    let argv = nul_argv(&argv_log);
    assert_eq!(argv.first().map(String::as_str), Some("build"));
    assert!(
        argv.windows(2)
            .any(|pair| pair == ["-p", "solstone-core-speakers-analyze"])
    );
    assert!(
        argv.windows(2)
            .any(|pair| pair == ["-p", "solstone-core-vad-analyze"])
    );
    let source_dir = temp
        .path
        .join("target/speakers-analyze-runtime-link/linux-x86_64");
    let recorded_env = fs::read_to_string(&env_log).expect("read Cargo environment");
    assert!(recorded_env.contains("ORT_PREFER_DYNAMIC_LINK=true"));
    assert!(recorded_env.contains(&format!(
        "ORT_LIB_PATH={}",
        fs::canonicalize(&source_dir)
            .expect("canonical source runtime directory")
            .display()
    )));

    let payload_dir = temp
        .path
        .join("core/target/lib/solstone-core-speakers-analyze");
    for name in SANDBOX_RUNTIME_NAMES {
        assert!(payload_dir.join(name).is_file());
        assert!(
            !fs::symlink_metadata(payload_dir.join(name))
                .expect("inspect final runtime entry")
                .file_type()
                .is_symlink(),
            "final runtime entry {name} must be a regular file"
        );
    }
}

#[test]
fn sandbox_processing_build_refuses_a_symlinked_target_library_directory() {
    let temp = TempDir::new("sandbox-processing-symlinked-library-directory");
    write_host_makefile(&temp.path, "Linux", "x86_64");
    let shims = temp.path.join("shims");
    fs::create_dir(&shims).expect("create Cargo shim directory");
    write_native_cargo_shim(&shims.join("cargo"));
    seed_runtime(&temp.path, "linux-x86_64", &SANDBOX_RUNTIME_NAMES, &[]);
    let target_dir = temp.path.join("core/target");
    fs::create_dir_all(&target_dir).expect("create target directory");
    let outside_dir = temp.path.join("outside-target");
    fs::create_dir(&outside_dir).expect("create outside directory");
    let sentinel = outside_dir.join("sentinel");
    fs::write(&sentinel, b"preserve me").expect("write outside sentinel");
    let target_library_dir = target_dir.join("lib");
    std::os::unix::fs::symlink(&outside_dir, &target_library_dir)
        .expect("link target library directory outside the target");
    let argv_log = temp.path.join("cargo.argv");
    let output = fixture_make_command(&temp.path, &shims, "build-sandbox-processing")
        .env("SOLSTONE_CARGO_ARGV", &argv_log)
        .env("SOLSTONE_CARGO_ENV", temp.path.join("cargo.env"))
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .expect("run sandbox processing symlink negative");
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains(target_library_dir.to_string_lossy().as_ref())
    );
    assert!(
        !argv_log.exists(),
        "symlinked target library directory invoked Cargo"
    );
    assert_eq!(
        fs::read(&sentinel).expect("read outside sentinel"),
        b"preserve me"
    );
}

#[test]
fn sandbox_processing_check_rejects_invalid_payload_before_helpers() {
    for state in ["missing", "corrupt", "symlink"] {
        let temp = TempDir::new(&format!("sandbox-processing-payload-{state}"));
        write_host_makefile(&temp.path, "Linux", "x86_64");
        let shims = temp.path.join("shims");
        fs::create_dir(&shims).expect("create Cargo shim directory");
        write_acquire_and_build_cargo_shim(&shims.join("cargo"), "");
        let target_dir = temp.path.join("core/target");
        let payload_dir = if state == "missing" {
            target_dir.join("lib/solstone-core-speakers-analyze")
        } else {
            seed_sandbox_payload(&target_dir)
        };
        if state == "corrupt" {
            fs::write(payload_dir.join(SANDBOX_RUNTIME_NAMES[1]), b"corrupt")
                .expect("corrupt final runtime entry");
        } else if state == "symlink" {
            fs::remove_file(payload_dir.join(SANDBOX_RUNTIME_NAMES[1]))
                .expect("remove final runtime entry");
            std::os::unix::fs::symlink(
                SANDBOX_RUNTIME_NAMES[0],
                payload_dir.join(SANDBOX_RUNTIME_NAMES[1]),
            )
            .expect("link final runtime entry");
        }
        write_sandbox_processing_helpers(&target_dir);
        let acquire_log = temp.path.join("acquire.log");
        let argv_log = temp.path.join("cargo.argv");
        let helper_env_log = temp.path.join("helper.env");
        let output =
            fixture_make_command(&temp.path, &shims, "check-rust-sandbox-processing-build")
                .env("SOLSTONE_ACQUIRE_LOG", &acquire_log)
                .env("SOLSTONE_CARGO_ARGV", &argv_log)
                .env("SOLSTONE_CARGO_ENV", temp.path.join("cargo.env"))
                .env("SOLSTONE_HELPER_ENV_LOG", &helper_env_log)
                .env_remove("CARGO_TARGET_DIR")
                .output()
                .expect("run sandbox processing payload negative");
        assert!(!output.status.success(), "{state} final payload passed");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("make build-sandbox-processing"));
        assert!(stderr.contains(EMPTY_SHA256));
        assert!(
            !argv_log.exists(),
            "check invoked Cargo for {state} payload"
        );
        assert!(
            !acquire_log.exists(),
            "check attempted acquisition/repair for {state} payload"
        );
        assert!(
            !helper_env_log.exists(),
            "check invoked helpers before rejecting {state} payload"
        );
        match state {
            "missing" => {
                assert!(
                    stderr.contains(
                        payload_dir
                            .join(SANDBOX_RUNTIME_NAMES[0])
                            .to_string_lossy()
                            .as_ref()
                    )
                );
                assert!(!payload_dir.exists(), "missing payload was repaired");
            }
            "corrupt" => {
                assert!(
                    stderr.contains(
                        payload_dir
                            .join(SANDBOX_RUNTIME_NAMES[1])
                            .to_string_lossy()
                            .as_ref()
                    )
                );
                assert_eq!(
                    fs::read(payload_dir.join(SANDBOX_RUNTIME_NAMES[1]))
                        .expect("read corrupt final runtime entry"),
                    b"corrupt"
                );
            }
            "symlink" => {
                let linked_runtime = payload_dir.join(SANDBOX_RUNTIME_NAMES[1]);
                assert!(stderr.contains(linked_runtime.to_string_lossy().as_ref()));
                assert_eq!(
                    fs::read(&linked_runtime).expect("read linked runtime content"),
                    b""
                );
                assert!(
                    fs::symlink_metadata(&linked_runtime)
                        .expect("inspect linked final runtime entry")
                        .file_type()
                        .is_symlink()
                );
            }
            _ => unreachable!("fixture state is known"),
        }
    }
}

#[test]
fn sandbox_processing_check_uses_only_the_existing_payload_and_clears_loader_paths() {
    let temp = TempDir::new("sandbox-processing-check");
    write_host_makefile(&temp.path, "Linux", "x86_64");
    let shims = temp.path.join("shims");
    fs::create_dir(&shims).expect("create Cargo shim directory");
    write_acquire_and_build_cargo_shim(&shims.join("cargo"), "");
    let target_dir = temp.path.join("core/target");
    seed_sandbox_payload(&target_dir);
    write_sandbox_processing_helpers(&target_dir);
    let acquire_log = temp.path.join("acquire.log");
    let argv_log = temp.path.join("cargo.argv");
    let helper_env_log = temp.path.join("helper.env");
    let output = fixture_make_command(&temp.path, &shims, "check-rust-sandbox-processing-build")
        .env("SOLSTONE_ACQUIRE_LOG", &acquire_log)
        .env("SOLSTONE_CARGO_ARGV", &argv_log)
        .env("SOLSTONE_CARGO_ENV", temp.path.join("cargo.env"))
        .env("SOLSTONE_HELPER_ENV_LOG", &helper_env_log)
        .env("LD_LIBRARY_PATH", "fixture-loader-path")
        .env("DYLD_LIBRARY_PATH", "fixture-loader-path")
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .expect("run sandbox processing check fixture");
    assert!(
        output.status.success(),
        "sandbox processing check failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!argv_log.exists(), "check invoked Cargo");
    assert!(!acquire_log.exists(), "check attempted acquisition/repair");
    let helper_env = fs::read_to_string(&helper_env_log).expect("read helper environment log");
    assert!(helper_env.contains("solstone-core-speakers-analyze LD=unset DYLD=unset"));
    assert!(helper_env.contains("solstone-core-vad-analyze LD=unset DYLD=unset"));
}

#[test]
fn every_linux_runtime_link_is_required_by_the_real_consumer() {
    let cases = [
        (
            "x86_64",
            "linux-x86_64",
            [
                "libonnxruntime.so.1.25.0",
                "libonnxruntime.so.1",
                "libonnxruntime.so",
            ],
        ),
        (
            "aarch64",
            "linux-aarch64",
            [
                "libonnxruntime.so.1.25.0",
                "libonnxruntime.so.1",
                "libonnxruntime.so",
            ],
        ),
    ];
    for (arch, target, names) in cases {
        for victim in names {
            for state in ["missing", "corrupt"] {
                let temp = TempDir::new("linux-onnx-consumer-negative");
                write_host_makefile(&temp.path, "Linux", arch);
                let shims = temp.path.join("shims");
                fs::create_dir(&shims).expect("create shims");
                write_native_cargo_shim(&shims.join("cargo"));
                write_executable(&shims.join("uname"), "#!/bin/sh\nprintf '%s\\n' Linux\n");
                let link_dir = seed_runtime(&temp.path, target, &names, &[]);
                if state == "missing" {
                    fs::remove_file(link_dir.join(victim)).expect("remove runtime fixture");
                } else {
                    fs::write(link_dir.join(victim), b"corrupt").expect("corrupt runtime fixture");
                }
                let argv_log = temp.path.join("cargo.argv");
                let output = Command::new("make")
                    .arg("check-rust-onnx-test")
                    .current_dir(&temp.path)
                    .env("PATH", fixture_path(&shims))
                    .env("SOLSTONE_CARGO_ARGV", &argv_log)
                    .env("SOLSTONE_CARGO_ENV", temp.path.join("cargo.env"))
                    .output()
                    .expect("run Linux ONNX consumer negative");
                assert!(
                    !output.status.success(),
                    "{target}/{victim} {state} greened"
                );
                let stderr = String::from_utf8_lossy(&output.stderr);
                assert!(
                    stderr.contains(victim),
                    "diagnostic omitted {victim}: {stderr}"
                );
                assert!(stderr.contains("make check-rust-onnx-stage"));
                assert!(
                    !argv_log.exists(),
                    "Cargo ran with {target}/{victim} {state}"
                );
            }
        }
    }
}

#[test]
fn checksum_verifier_must_prove_itself_before_runtime_data_is_judged() {
    for (body, expected) in [
        ("exit 19", "failed its known-input check"),
        (
            "printf '%s\\n' not-a-digest",
            "failed its known-input check",
        ),
    ] {
        let temp = TempDir::new("onnx-verifier-negative");
        write_host_makefile(&temp.path, "Linux", "x86_64");
        let shims = temp.path.join("shims");
        fs::create_dir(&shims).expect("create shims");
        let verifier = shims.join("checksum");
        write_executable(&verifier, &format!("#!/bin/sh\n{body}\n"));
        replace_linux_fixture_verifier(&temp.path, &verifier);
        let python_sentinel = temp.path.join("python-ran");
        write_executable(
            &shims.join("python3"),
            "#!/bin/sh\n: > \"$SOLSTONE_PYTHON_SENTINEL\"\nexit 97\n",
        );
        let output = Command::new("make")
            .arg("check-rust-onnx-stage")
            .current_dir(&temp.path)
            .env("PATH", fixture_path(&shims))
            .env("SOLSTONE_PYTHON_SENTINEL", &python_sentinel)
            .output()
            .expect("run checksum verifier negative");
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(expected),
            "wrong verifier diagnostic: {stderr}"
        );
        assert!(stderr.contains("install or repair"));
        assert!(!python_sentinel.exists(), "broken verifier invoked Python");
    }

    for state in ["missing", "corrupt", "valid"] {
        let temp = TempDir::new(&format!("pdf-readiness-{state}"));
        write_host_makefile(&temp.path, "Linux", "x86_64");
        let library = temp
            .path
            .join("target/pdfium-runtime-link/linux-x86_64/libpdfium.so");
        if state != "missing" {
            fs::create_dir_all(library.parent().expect("PDF runtime parent"))
                .expect("create PDF runtime directory");
            let bytes = if state == "valid" {
                b"".as_slice()
            } else {
                b"corrupt".as_slice()
            };
            fs::write(&library, bytes).expect("write PDF runtime fixture");
        }
        let output = Command::new("make")
            .arg("check-rust-pdf-ready")
            .current_dir(&temp.path)
            .output()
            .expect("run PDF readiness control");
        if state == "valid" {
            assert!(
                output.status.success(),
                "valid PDF runtime failed readiness: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        } else {
            assert!(
                !output.status.success(),
                "{state} PDF runtime passed readiness"
            );
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(stderr.contains("invalid pinned host PDFium runtime file"));
            assert!(stderr.contains("run 'make check-rust-pdf-stage' and retry"));
        }
    }
}

#[test]
fn checksum_input_failure_is_not_misreported_as_a_broken_verifier() {
    let temp = TempDir::new("onnx-checksum-input-failure");
    write_host_makefile(&temp.path, "Linux", "x86_64");
    let shims = temp.path.join("shims");
    fs::create_dir(&shims).expect("create shims");
    let verifier = shims.join("checksum");
    write_executable(
        &verifier,
        "#!/bin/sh\nset -eu\nlast=\nfor argument in \"$@\"; do last=$argument; done\nprintf '%s\\n' \"$last\" >> \"$SOLSTONE_HASH_LOG\"\ncase \"$last\" in\n  *solstone-onnx-hash-probe-*) printf '1629c6bcea388b9f721343d214f545f712c0bc70ed9f34866a08b0f8ccb2edb7  %s\\n' \"$last\" ;;\n  *) exit 31 ;;\nesac\n",
    );
    replace_linux_fixture_verifier(&temp.path, &verifier);
    let names = [
        "libonnxruntime.so.1.25.0",
        "libonnxruntime.so.1",
        "libonnxruntime.so",
    ];
    seed_runtime(&temp.path, "linux-x86_64", &names, &[]);
    let hash_log = temp.path.join("hash.log");
    let acquire_sentinel = temp.path.join("acquire-ran");
    write_acquire_shim(
        &shims.join("cargo"),
        "    : > \"$SOLSTONE_ACQUIRE_SENTINEL\"\n    exit 97\n",
    );
    let output = Command::new("make")
        .arg("check-rust-onnx-stage")
        .current_dir(&temp.path)
        .env("PATH", fixture_path(&shims))
        .env("SOLSTONE_HASH_LOG", &hash_log)
        .env("SOLSTONE_ACQUIRE_SENTINEL", &acquire_sentinel)
        .output()
        .expect("run checksum input failure fixture");
    assert!(!output.status.success());
    let calls = fs::read_to_string(hash_log).expect("read checksum call order");
    let calls = calls.lines().collect::<Vec<_>>();
    assert_eq!(calls.len(), 2, "unexpected checksum call order: {calls:?}");
    assert!(calls[0].contains("solstone-onnx-hash-probe-"));
    assert!(calls[1].ends_with(names[0]));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(names[0]));
    assert!(stderr.contains("checksum input failure"));
    assert!(stderr.contains("make check-rust-onnx-stage"));
    assert!(!stderr.contains("install or repair that verifier"));
    assert!(
        acquire_sentinel.exists(),
        "repairable input failure skipped staging"
    );
}

#[test]
fn supported_linux_skips_the_macos_gate_before_tool_requirements() {
    let temp = TempDir::new("linux-macos-skip");
    write_host_makefile(&temp.path, "Linux", "x86_64");
    let output = Command::new("/usr/bin/make")
        .arg("check-rust-macos")
        .current_dir(&temp.path)
        .env("PATH", "/path-with-no-tools")
        .output()
        .expect("run Linux macOS-gate skip");
    assert!(
        output.status.success(),
        "Linux skip reached a tool requirement: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("not run on Linux/x86_64"));
}

#[test]
fn unsupported_host_fails_only_when_a_host_gate_is_selected() {
    let temp = TempDir::new("unsupported-host");
    write_host_makefile(&temp.path, "Plan9", "mips");
    let unrelated = Command::new("make")
        .args(["-n", "check-rust-fmt"])
        .current_dir(&temp.path)
        .output()
        .expect("dry-run unrelated target");
    assert!(
        unrelated.status.success(),
        "unsupported host broke Make parsing"
    );

    let output = Command::new("make")
        .arg("check-rust-macos")
        .current_dir(&temp.path)
        .output()
        .expect("run unsupported host gate");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Plan9/mips"));
    assert!(stderr.contains("supported"));
}

#[test]
fn service_legacy_evidence_command_graph_is_selectable_and_resolves_staging_root() {
    let root = repo_root();
    let root_metadata_output = Command::new("cargo")
        .args([
            "metadata",
            "--manifest-path",
            "core/Cargo.toml",
            "--locked",
            "--format-version",
            "1",
            "--no-deps",
        ])
        .current_dir(&root)
        .output()
        .expect("root cargo metadata runs");
    assert!(
        root_metadata_output.status.success(),
        "root cargo metadata must succeed: {}",
        String::from_utf8_lossy(&root_metadata_output.stderr)
    );
    let root_metadata: serde_json::Value =
        serde_json::from_slice(&root_metadata_output.stdout).expect("root metadata JSON parses");
    let selected_ids = root_metadata["workspace_members"]
        .as_array()
        .expect("workspace_members array");
    let default_ids = root_metadata["workspace_default_members"]
        .as_array()
        .expect("workspace_default_members array");
    for ids in [selected_ids, default_ids] {
        assert!(
            ids.iter().all(|id| !id
                .as_str()
                .expect("package id string")
                .contains("solstone-core-service-legacy-evidence")),
            "ordinary root Cargo selection must exclude the evidence package"
        );
    }

    let standalone = root.join("core/crates/solstone-core-service-legacy-evidence/Cargo.toml");
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--manifest-path",
            standalone.to_str().expect("manifest path is UTF-8"),
            "--locked",
            "--format-version",
            "1",
            "--no-deps",
        ])
        .current_dir(&root)
        .output()
        .expect("standalone cargo metadata runs");
    assert!(
        output.status.success(),
        "standalone evidence manifest must remain directly selectable: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("metadata JSON parses");
    let packages = metadata["packages"].as_array().expect("packages array");
    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0]["name"], "solstone-core-service-legacy-evidence");

    for target in [
        "check-service-legacy-evidence",
        "service-legacy-evidence-capture",
    ] {
        let dry_run = Command::new("make")
            .args(["-n", target])
            .env("PATH", "/usr/bin:/bin")
            .current_dir(&root)
            .output()
            .expect("uv-free make dry run starts");
        assert!(
            dry_run.status.success(),
            "{target} must be selectable without uv: {}",
            String::from_utf8_lossy(&dry_run.stderr)
        );
    }

    let staged = "/tmp/service-legacy-staged-evidence-control";
    let make_fragment = tempfile::NamedTempFile::new().expect("temporary Make fragment opens");
    fs::write(
        make_fragment.path(),
        "print-service-evidence-root:\n\t@printf '%s\\n' '$(SERVICE_LEGACY_EVIDENCE_ROOT)'\n",
    )
    .expect("temporary Make fragment writes");
    let resolved = Command::new("make")
        .args(["-s", "--no-print-directory", "-f", "Makefile", "-f"])
        .arg(make_fragment.path())
        .args(["print-service-evidence-root", "UV=/bin/true"])
        .env("SERVICE_LEGACY_EVIDENCE_ROOT", staged)
        .current_dir(&root)
        .output()
        .expect("make resolves the staged evidence root");
    assert!(
        resolved.status.success(),
        "make failed to resolve staged evidence root: {}",
        String::from_utf8_lossy(&resolved.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&resolved.stdout).trim(), staged);
}

fn windows_transport_fixture(name: &str) -> TempDir {
    let temp = TempDir::new(name);
    let scripts = temp.path.join("scripts");
    fs::create_dir(&scripts).expect("create transport fixture scripts");
    write_executable(
        &scripts.join("check-win-sync-tree.sh"),
        include_str!("../../../../scripts/check-win-sync-tree.sh"),
    );
    write_executable(
        &scripts.join("sync-win-host.sh"),
        include_str!("../../../../scripts/sync-win-host.sh"),
    );
    write_executable(
        &scripts.join("win-host-ci.sh"),
        include_str!("../../../../scripts/win-host-ci.sh"),
    );
    write_executable(
        &scripts.join("win-host-ci-landing.sh"),
        include_str!("../../../../scripts/win-host-ci-landing.sh"),
    );
    write_executable(&scripts.join("flock"), "#!/bin/sh\nexit 0\n");
    fs::create_dir(temp.path.join("core")).expect("create fixture core directory");
    fs::write(temp.path.join("core/Cargo.lock"), b"version = 4\n")
        .expect("write fixture Cargo.lock");
    for arguments in [
        &["init", "-q"][..],
        &["config", "user.name", "transport fixture"][..],
        &["config", "user.email", "transport@example.invalid"][..],
        &[
            "add",
            "core/Cargo.lock",
            "scripts/check-win-sync-tree.sh",
            "scripts/sync-win-host.sh",
            "scripts/win-host-ci.sh",
            "scripts/win-host-ci-landing.sh",
            "scripts/flock",
        ][..],
        &["commit", "-q", "-m", "fixture"][..],
    ] {
        let output = Command::new("git")
            .args(arguments)
            .current_dir(&temp.path)
            .output()
            .expect("run fixture Git command");
        assert!(
            output.status.success(),
            "fixture git {arguments:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    temp
}

fn write_transport_scp_shim(temp: &TempDir) -> (PathBuf, PathBuf) {
    let shim = temp.path.join(".git/scp-shim");
    let log = temp.path.join(".git/scp.log");
    write_executable(
        &shim,
        "#!/bin/sh\nset -eu\nprintf '%s\\n' \"$*\" >> \"$SOLSTONE_SCP_LOG\"\n",
    );
    (shim, log)
}

const VALID_NATIVE_RECEIPTS: [(&str, &str); 31] = [
    ("JOURNAL_WIN_CI_FFMPEG_TOOLS", "executed/pass"),
    (
        "JOURNAL_WIN_CI_FFMPEG_TOOL_MSYS2_BASE",
        "msys2-base.sfx.exe sha256=1111111111111111111111111111111111111111111111111111111111111111 size=1",
    ),
    (
        "JOURNAL_WIN_CI_FFMPEG_TOOL_MAKE",
        "make.zip sha256=2222222222222222222222222222222222222222222222222222222222222222 size=2",
    ),
    (
        "JOURNAL_WIN_CI_FFMPEG_TOOL_NASM",
        "nasm.zip sha256=3333333333333333333333333333333333333333333333333333333333333333 size=3",
    ),
    (
        "JOURNAL_WIN_CI_FFMPEG_TOOL_LLVM",
        "llvm.tar.xz sha256=4444444444444444444444444444444444444444444444444444444444444444 size=4",
    ),
    ("JOURNAL_WIN_CI_RUNTIME_COMPONENTS", "executed/pass"),
    (
        "JOURNAL_WIN_CI_LAUNCH_ENVIRONMENT_PREPARATION",
        "executed/pass",
    ),
    ("JOURNAL_WIN_CI_LAUNCH_PATH_PREPARATION", "executed/pass"),
    (
        "JOURNAL_WIN_CI_JOB_LIST_NO_HANDLE_INHERITANCE",
        "executed/pass",
    ),
    ("JOURNAL_WIN_CI_JOB_PROCESS_OWNER", "executed/pass"),
    ("JOURNAL_WIN_CI_JOB_LAST_HANDLE_NEGATIVE", "executed/pass"),
    ("JOURNAL_WIN_CI_MANAGED_PROCESS_FACADE", "executed/pass"),
    ("JOURNAL_WIN_CI_TARGET_WINDOWS_PAYLOAD", "executed/pass"),
    ("JOURNAL_WIN_CI_TARGET_WINDOWS_CREATE_ONLY", "executed/pass"),
    (
        "JOURNAL_WIN_CI_TARGET_WINDOWS_CREATE_ONLY_PROTOCOL",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_TARGET_WINDOWS_INSTALL_FILE",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_TARGET_WINDOWS_INSTALL_FILE_PROTOCOL",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_TARGET_WINDOWS_OPLOG_NAMESPACE",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_TARGET_WINDOWS_OPLOG_LIVENESS",
        "executed/pass",
    ),
    ("JOURNAL_WIN_CI_NTFS_PUBLICATION", "executed/pass"),
    ("JOURNAL_WIN_CI_NTFS_PUBLICATION_FILESYSTEM", "NTFS"),
    ("JOURNAL_WIN_CI_REFS_PUBLICATION", "executed/pass"),
    ("JOURNAL_WIN_CI_REFS_PUBLICATION_FILESYSTEM", "ReFS"),
    ("JOURNAL_WIN_CI_CORTEX_USE_NTFS", "executed/pass"),
    ("JOURNAL_WIN_CI_CORTEX_USE_NTFS_FILESYSTEM", "NTFS"),
    ("JOURNAL_WIN_CI_CORTEX_USE_REFS", "executed/pass"),
    ("JOURNAL_WIN_CI_CORTEX_USE_REFS_FILESYSTEM", "ReFS"),
    (
        "JOURNAL_WIN_CI_NTFS_OPERATIONAL_LOG_DISCOVERY",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_NTFS_OPERATIONAL_LOG_DISCOVERY_FILESYSTEM",
        "NTFS",
    ),
    (
        "JOURNAL_WIN_CI_REFS_OPERATIONAL_LOG_DISCOVERY",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_REFS_OPERATIONAL_LOG_DISCOVERY_FILESYSTEM",
        "ReFS",
    ),
];

const VALID_CORTEX_NAMESPACE_RECEIPTS: [(&str, &str); 28] = [
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_CREATE_ADMIT",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_CREATE_ADMIT_FILESYSTEM",
        "NTFS",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_WRONG_KIND_REPARSE",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_WRONG_KIND_REPARSE_FILESYSTEM",
        "NTFS",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_RETAINED_ROOT",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_RETAINED_ROOT_FILESYSTEM",
        "NTFS",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_RETAINED_HEALTH",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_RETAINED_HEALTH_FILESYSTEM",
        "NTFS",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_FAILURE_MAPPING",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_FAILURE_MAPPING_FILESYSTEM",
        "NTFS",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_PRESERVATION",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_PRESERVATION_FILESYSTEM",
        "NTFS",
    ),
    ("JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_LOCK", "executed/pass"),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_NTFS_LOCK_FILESYSTEM",
        "NTFS",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_CREATE_ADMIT",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_CREATE_ADMIT_FILESYSTEM",
        "ReFS",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_WRONG_KIND_REPARSE",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_WRONG_KIND_REPARSE_FILESYSTEM",
        "ReFS",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_RETAINED_ROOT",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_RETAINED_ROOT_FILESYSTEM",
        "ReFS",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_RETAINED_HEALTH",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_RETAINED_HEALTH_FILESYSTEM",
        "ReFS",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_FAILURE_MAPPING",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_FAILURE_MAPPING_FILESYSTEM",
        "ReFS",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_PRESERVATION",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_PRESERVATION_FILESYSTEM",
        "ReFS",
    ),
    ("JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_LOCK", "executed/pass"),
    (
        "JOURNAL_WIN_CI_CORTEX_NAMESPACE_REFS_LOCK_FILESYSTEM",
        "ReFS",
    ),
];

const VALID_NATIVE_RECEIPT_TAIL: [(&str, &str); 4] = [
    (
        "JOURNAL_WIN_CI_NTFS_STALE_HEARTBEAT_CLEANUP",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_NTFS_STALE_HEARTBEAT_CLEANUP_FILESYSTEM",
        "NTFS",
    ),
    (
        "JOURNAL_WIN_CI_REFS_STALE_HEARTBEAT_CLEANUP",
        "executed/pass",
    ),
    (
        "JOURNAL_WIN_CI_REFS_STALE_HEARTBEAT_CLEANUP_FILESYSTEM",
        "ReFS",
    ),
];

#[derive(Clone, Debug)]
struct NativeReceiptScenario {
    name: String,
    before_acknowledgement: Vec<String>,
    after_acknowledgement: Vec<String>,
    expected_diagnostic_key: Option<&'static str>,
}

#[derive(Clone, Copy, Debug)]
enum ReceiptMutation {
    Omit,
    Duplicate,
    Replace(&'static str),
    MoveAfterAcknowledgement,
}

fn valid_native_receipts() -> Vec<String> {
    VALID_NATIVE_RECEIPTS
        .into_iter()
        .chain(VALID_CORTEX_NAMESPACE_RECEIPTS)
        .chain(VALID_NATIVE_RECEIPT_TAIL)
        .map(|(key, value)| format!("{key}={value}"))
        .collect()
}

fn receipt_scenario(
    name: &str,
    key: &'static str,
    diagnostic_key: &'static str,
    mutation: ReceiptMutation,
) -> NativeReceiptScenario {
    let valid = valid_native_receipts();
    let prefix = format!("{key}=");
    let index = valid
        .iter()
        .position(|line| line.starts_with(&prefix))
        .unwrap_or_else(|| panic!("valid receipt stream missing {key}"));
    assert_eq!(
        valid
            .iter()
            .filter(|line| line.starts_with(&prefix))
            .count(),
        1,
        "valid receipt stream must contain exactly one {key}"
    );
    let original = valid[index].clone();
    let mut before = valid.clone();
    let mut after = Vec::new();
    match mutation {
        ReceiptMutation::Omit => {
            before.remove(index);
            let mut restored = before.clone();
            restored.insert(index, original);
            assert_eq!(restored, valid, "omit scenario changed another receipt");
        }
        ReceiptMutation::Duplicate => {
            before.insert(index + 1, original.clone());
            let mut restored = before.clone();
            assert_eq!(restored.remove(index + 1), original);
            assert_eq!(
                restored, valid,
                "duplicate scenario changed another receipt"
            );
        }
        ReceiptMutation::Replace(replacement) => {
            before[index] = format!("{key}={replacement}");
            assert_eq!(
                before
                    .iter()
                    .zip(&valid)
                    .filter(|(left, right)| left != right)
                    .count(),
                1,
                "replacement scenario changed more than one receipt"
            );
        }
        ReceiptMutation::MoveAfterAcknowledgement => {
            after.push(before.remove(index));
            assert_eq!(after, vec![original.clone()]);
            let mut restored = before.clone();
            restored.insert(index, after[0].clone());
            assert_eq!(restored, valid, "ordering scenario changed another receipt");
        }
    }
    NativeReceiptScenario {
        name: name.to_owned(),
        before_acknowledgement: before,
        after_acknowledgement: after,
        expected_diagnostic_key: Some(diagnostic_key),
    }
}

fn native_receipt_scenarios() -> Vec<NativeReceiptScenario> {
    let valid = valid_native_receipts();
    let mut scenarios = vec![
        NativeReceiptScenario {
            name: "valid".into(),
            before_acknowledgement: valid.clone(),
            after_acknowledgement: Vec::new(),
            expected_diagnostic_key: None,
        },
        NativeReceiptScenario {
            name: "missing".into(),
            before_acknowledgement: valid[..7].to_vec(),
            after_acknowledgement: Vec::new(),
            expected_diagnostic_key: None,
        },
        NativeReceiptScenario {
            name: "duplicate".into(),
            before_acknowledgement: {
                let mut receipts = valid.clone();
                receipts.push("JOURNAL_WIN_CI_REFS_PUBLICATION=executed/pass".into());
                receipts
            },
            after_acknowledgement: Vec::new(),
            expected_diagnostic_key: None,
        },
        NativeReceiptScenario {
            name: "filesystem-extra".into(),
            before_acknowledgement: {
                let mut receipts = valid.clone();
                receipts.push("JOURNAL_WIN_CI_REFS_PUBLICATION_FILESYSTEM=NTFS".into());
                receipts
            },
            after_acknowledgement: Vec::new(),
            expected_diagnostic_key: None,
        },
        NativeReceiptScenario {
            name: "post".into(),
            before_acknowledgement: Vec::new(),
            after_acknowledgement: valid,
            expected_diagnostic_key: None,
        },
    ];
    // One scenario per distinct refusal path in the driver's receipt
    // validator, not one per key: every native receipt goes through the same
    // `require_native_receipt`, and the cortex namespace receipts through the
    // same loop over it. Exhausting every key against every mutation ran 153
    // driver passes (~28k processes, minutes on macOS) to re-prove one
    // function; the valid stream above already proves the full set is
    // accepted.
    let ntfs_oplog = "JOURNAL_WIN_CI_NTFS_OPERATIONAL_LOG_DISCOVERY";
    let ntfs_oplog_filesystem = "JOURNAL_WIN_CI_NTFS_OPERATIONAL_LOG_DISCOVERY_FILESYSTEM";
    let (cortex_namespace, _) = VALID_CORTEX_NAMESPACE_RECEIPTS[0];
    for (name, key, diagnostic_key, mutation) in [
        (
            "receipt-runtime-components-omit",
            "JOURNAL_WIN_CI_RUNTIME_COMPONENTS",
            "runtime component",
            ReceiptMutation::Omit,
        ),
        (
            "receipt-runtime-components-post",
            "JOURNAL_WIN_CI_RUNTIME_COMPONENTS",
            "runtime component",
            ReceiptMutation::MoveAfterAcknowledgement,
        ),
        (
            "receipt-native-omit",
            ntfs_oplog,
            ntfs_oplog,
            ReceiptMutation::Omit,
        ),
        (
            "receipt-native-duplicate",
            ntfs_oplog,
            ntfs_oplog,
            ReceiptMutation::Duplicate,
        ),
        (
            "receipt-native-wrong-value",
            ntfs_oplog,
            ntfs_oplog,
            ReceiptMutation::Replace("fixture-invalid"),
        ),
        (
            "receipt-native-wrong-filesystem",
            ntfs_oplog_filesystem,
            ntfs_oplog,
            ReceiptMutation::Replace("ReFS"),
        ),
        (
            "receipt-native-post",
            ntfs_oplog,
            ntfs_oplog,
            ReceiptMutation::MoveAfterAcknowledgement,
        ),
        (
            "receipt-cortex-namespace-omit",
            cortex_namespace,
            cortex_namespace,
            ReceiptMutation::Omit,
        ),
    ] {
        scenarios.push(receipt_scenario(name, key, diagnostic_key, mutation));
    }
    scenarios
}

fn shell_receipt_lines(lines: &[String]) -> String {
    lines
        .iter()
        .map(|line| format!("printf '%s\\n' '{line}'\n"))
        .collect()
}

fn write_native_receipt_ssh_shim(
    temp: &TempDir,
    scenario: &NativeReceiptScenario,
) -> (PathBuf, PathBuf) {
    let shim = temp.path.join(".git/native-receipt-ssh-shim");
    let log = temp.path.join(".git/native-receipt-ssh.log");
    let script = r#"#!/bin/sh
set -eu
printf '%s\n' "$*" >> "$SOLSTONE_SSH_LOG"
snapshot_sha=$(sed -n 's/^  "commit": "\([0-9a-f]*\)",$/\1/p' target/win-host-ci-source-binding.json)
cargo_lock_sha256=$(sed -n 's/^  "cargo_lock_sha256": "\([0-9a-f]*\)"$/\1/p' target/win-host-ci-source-binding.json)
case "$*" in
  *"\$env:JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST = '1'"*) cloud=passed ;;
  *) cloud=skipped ;;
esac
printf 'JOURNAL_WIN_CI_HEAD=%s\n' "$snapshot_sha"
printf 'JOURNAL_WIN_CI_CARGO_LOCK_SHA256=%s\n' "$cargo_lock_sha256"
printf 'JOURNAL_WIN_CI_CLOUD_SYNC_EVIDENCE=%s\n' "$cloud"
printf '%s\n' 'JOURNAL_WIN_CI_ORDINARY_OWNER_EVIDENCE=passed'
printf '%s\n' 'JOURNAL_WIN_CI_BACKUP_EVIDENCE=not-run'
printf '%s\n' 'JOURNAL_WIN_CI_ORDINARY_OWNER_REFS=passed'
__BEFORE_ACKNOWLEDGEMENT__
printf '%s\n' '=== JOURNAL_WIN_CI_OK: fixture ==='
__AFTER_ACKNOWLEDGEMENT__
"#
    .replace(
        "__BEFORE_ACKNOWLEDGEMENT__\n",
        &shell_receipt_lines(&scenario.before_acknowledgement),
    )
    .replace(
        "__AFTER_ACKNOWLEDGEMENT__\n",
        &shell_receipt_lines(&scenario.after_acknowledgement),
    );
    write_executable(&shim, &script);
    (shim, log)
}

fn run_native_receipt_driver(
    temp: &TempDir,
    scp: &Path,
    scp_log: &Path,
    ssh: &Path,
    ssh_log: &Path,
    extra_environment: &[(&str, &str)],
) -> std::process::Output {
    Command::new("sh")
        .arg("scripts/win-host-ci.sh")
        .current_dir(&temp.path)
        .env("WIN_REMOTE_HOST", "fake@example.invalid")
        .env("SCP", scp)
        .env("SSH", ssh)
        .env("SOLSTONE_SCP_LOG", scp_log)
        .env("SOLSTONE_SSH_LOG", ssh_log)
        .env_remove("JOURNAL_WIN_CI_RUN_BACKUP")
        .env_remove("SOLSTONE_NATIVE_RESTIC")
        .env_remove("SOLSTONE_NATIVE_RCLONE")
        .env_remove("SOLPBC_WINBUILD_TRAIN")
        .env_remove("SOLPBC_BOOTSTRAP_HOLDER")
        .env_remove("SOLPBC_BOOTSTRAP_OPERATOR_HOST")
        .env_remove("SOLPBC_CI_CALLER")
        .env_remove("SOLPBC_CI_OPERATOR_HOST")
        .env_remove("EXTRO_SESSION")
        .env_remove("HOPPER_LID")
        .envs(extra_environment.iter().copied())
        .env("SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT", "solbuild")
        .env("SOLSTONE_JOURNAL_WIN_REFS_ROOT", "C:\\refs")
        .env("PATH", fixture_path(&temp.path.join("scripts")))
        .output()
        .expect("run mandatory native receipt driver")
}

#[test]
fn windows_native_driver_requires_all_source_originated_receipt_pairs() {
    for scenario in native_receipt_scenarios() {
        let temp = windows_transport_fixture(&format!("windows-native-receipt-{}", scenario.name));
        let (scp, scp_log) = write_transport_scp_shim(&temp);
        let (ssh, ssh_log) = write_native_receipt_ssh_shim(&temp, &scenario);
        let output = run_native_receipt_driver(&temp, &scp, &scp_log, &ssh, &ssh_log, &[]);
        assert_eq!(
            output.status.success(),
            scenario.name == "valid",
            "receipt scenario {} had unexpected result:\nstdout:\n{}\nstderr:\n{}",
            scenario.name,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        if let Some(key) = scenario.expected_diagnostic_key {
            assert!(
                String::from_utf8_lossy(&output.stderr).contains(key),
                "receipt scenario {} failed for the wrong marker:\n{}",
                scenario.name,
                String::from_utf8_lossy(&output.stderr)
            );
        }
        if scenario.name == "valid" {
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(stdout.contains("JOURNAL_WIN_HOST_CI_VERIFIED"));
            assert!(stdout.contains("ntfs_operational_log_discovery=executed/pass"));
            assert!(stdout.contains("refs_operational_log_discovery=executed/pass"));
            let forwarded = fs::read_to_string(&ssh_log).expect("read native receipt SSH command");
            assert!(forwarded.contains("$env:SOLSTONE_JOURNAL_WIN_REFS_ROOT = 'C:\\refs'"));
            assert!(!forwarded.contains("JOURNAL_WIN_CI_REQUIRE_REFS_PUBLICATION"));
        }
    }
}

#[test]
fn windows_native_driver_carries_a_reservation_name_only_when_set() {
    let valid = native_receipt_scenarios()
        .into_iter()
        .find(|scenario| scenario.name == "valid")
        .expect("positive receipt fixture");
    for (name, value) in [
        ("unset", None),
        ("named", Some("overnight-release-261119")),
        ("quote", Some("release'; Remove-Item C:\\")),
        ("newline", Some("release\n$env:X = 1")),
    ] {
        let temp = windows_transport_fixture(&format!("windows-train-name-{name}"));
        let (scp, scp_log) = write_transport_scp_shim(&temp);
        let (ssh, ssh_log) = write_native_receipt_ssh_shim(&temp, &valid);
        let environment: Vec<(&str, &str)> = value
            .map(|v| ("SOLPBC_WINBUILD_TRAIN", v))
            .into_iter()
            .collect();
        let output = run_native_receipt_driver(&temp, &scp, &scp_log, &ssh, &ssh_log, &environment);
        let stderr = String::from_utf8_lossy(&output.stderr);
        match name {
            "unset" | "named" => {
                assert!(output.status.success(), "{name}: {stderr}");
                let forwarded = fs::read_to_string(&ssh_log).expect("read forwarded SSH command");
                let line = "$env:SOLPBC_WINBUILD_TRAIN = 'overnight-release-261119'\n$env:EXPECTED_JOURNAL_COMMIT = ";
                assert_eq!(
                    forwarded.contains(line),
                    name == "named",
                    "{name}: {forwarded}"
                );
                assert_eq!(
                    forwarded.contains("SOLPBC_WINBUILD_TRAIN"),
                    name == "named",
                    "{name}: {forwarded}"
                );
            }
            _ => {
                assert!(!output.status.success(), "{name} was accepted");
                assert!(
                    stderr.contains("SOLPBC_WINBUILD_TRAIN must be"),
                    "{name}: {stderr}"
                );
                assert!(!ssh_log.exists(), "{name} reached the host");
            }
        }
    }
}

#[test]
fn windows_native_driver_forwards_caller_identity_and_marks_untracked_callers() {
    let valid = native_receipt_scenarios()
        .into_iter()
        .find(|scenario| scenario.name == "valid")
        .expect("positive receipt fixture");
    for (name, extra_env) in [
        (
            "explicit",
            vec![
                ("SOLPBC_BOOTSTRAP_HOLDER", "sess1234"),
                ("SOLPBC_BOOTSTRAP_OPERATOR_HOST", "driver-box"),
            ],
        ),
        (
            "ambient-session",
            vec![
                ("EXTRO_SESSION", "sess5678"),
                ("SOLPBC_BOOTSTRAP_OPERATOR_HOST", "driver-box"),
            ],
        ),
        (
            "untracked",
            vec![
                ("USER", "tester"),
                ("SOLPBC_BOOTSTRAP_OPERATOR_HOST", "driver-box"),
            ],
        ),
        (
            "unsafe-holder",
            vec![("SOLPBC_BOOTSTRAP_HOLDER", "bad'; Remove-Item C:\\")],
        ),
        (
            "unsafe-host",
            vec![("SOLPBC_BOOTSTRAP_OPERATOR_HOST", "bad;host")],
        ),
    ] {
        let temp = windows_transport_fixture(&format!("windows-caller-id-{name}"));
        let (scp, scp_log) = write_transport_scp_shim(&temp);
        let (ssh, ssh_log) = write_native_receipt_ssh_shim(&temp, &valid);
        let output = run_native_receipt_driver(&temp, &scp, &scp_log, &ssh, &ssh_log, &extra_env);
        let stderr = String::from_utf8_lossy(&output.stderr);
        match name {
            "explicit" => {
                assert!(output.status.success(), "{name}: {stderr}");
                let forwarded = fs::read_to_string(&ssh_log).expect("read forwarded SSH command");
                assert!(
                    forwarded.contains("$env:SOLPBC_BOOTSTRAP_HOLDER = 'sess1234'"),
                    "{forwarded}"
                );
                assert!(
                    forwarded.contains("$env:SOLPBC_BOOTSTRAP_OPERATOR_HOST = 'driver-box'"),
                    "{forwarded}"
                );
            }
            "ambient-session" => {
                assert!(output.status.success(), "{name}: {stderr}");
                let forwarded = fs::read_to_string(&ssh_log).expect("read forwarded SSH command");
                assert!(
                    forwarded.contains("$env:SOLPBC_BOOTSTRAP_HOLDER = 'sess5678'"),
                    "{forwarded}"
                );
                assert!(
                    forwarded.contains("$env:SOLPBC_BOOTSTRAP_OPERATOR_HOST = 'driver-box'"),
                    "{forwarded}"
                );
            }
            "untracked" => {
                assert!(output.status.success(), "{name}: {stderr}");
                let forwarded = fs::read_to_string(&ssh_log).expect("read forwarded SSH command");
                assert!(
                    forwarded.contains("$env:SOLPBC_BOOTSTRAP_HOLDER = 'untracked:tester@"),
                    "{forwarded}"
                );
                assert!(
                    forwarded.contains("$env:SOLPBC_BOOTSTRAP_OPERATOR_HOST = 'driver-box'"),
                    "{forwarded}"
                );
            }
            "unsafe-holder" => {
                assert!(!output.status.success(), "{name} was accepted");
                assert!(
                    stderr.contains("SOLPBC_BOOTSTRAP_HOLDER must be"),
                    "{stderr}"
                );
                assert!(!ssh_log.exists(), "{name} reached the host");
            }
            "unsafe-host" => {
                assert!(!output.status.success(), "{name} was accepted");
                assert!(
                    stderr.contains("SOLPBC_BOOTSTRAP_OPERATOR_HOST must be"),
                    "{stderr}"
                );
                assert!(!ssh_log.exists(), "{name} reached the host");
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn windows_native_driver_binds_backup_selection_and_receipts() {
    let valid = native_receipt_scenarios()
        .into_iter()
        .find(|scenario| scenario.name == "valid")
        .expect("positive receipt fixture");
    let round_trip = "JOURNAL_WIN_CI_BACKUP_ROUND_TRIP=executed/pass";
    let cleanup = "JOURNAL_WIN_CI_BACKUP_JOB_CLEANUP=executed/pass";
    for scenario in [
        "valid",
        "missing",
        "duplicate",
        "wrong-evidence",
        "post-ack",
        "not-selected",
        "invalid-option",
        "missing-input",
        "newline-input",
    ] {
        let temp = windows_transport_fixture(&format!("windows-backup-{scenario}"));
        let (scp, scp_log) = write_transport_scp_shim(&temp);
        let (ssh, ssh_log) = write_native_receipt_ssh_shim(&temp, &valid);
        let evidence = if scenario == "wrong-evidence" || scenario == "not-selected" {
            "not-run"
        } else {
            "executed/pass"
        };
        let mut lines = vec![
            format!("JOURNAL_WIN_CI_BACKUP_EVIDENCE={evidence}"),
            cleanup.into(),
        ];
        if scenario != "missing" {
            lines.push(round_trip.into());
        }
        if scenario == "duplicate" {
            lines.push(round_trip.into());
        }
        let mut shim = fs::read_to_string(&ssh).expect("read shim");
        let old = "printf '%s\\n' 'JOURNAL_WIN_CI_BACKUP_EVIDENCE=not-run'\n";
        assert!(shim.contains(old));
        shim = shim.replace(old, "");
        let receipt = shell_receipt_lines(&lines);
        if scenario == "post-ack" {
            shim.push_str(&receipt);
        } else {
            shim = shim.replace(
                "printf '%s\\n' '=== JOURNAL_WIN_CI_OK: fixture ==='",
                &format!("{receipt}printf '%s\\n' '=== JOURNAL_WIN_CI_OK: fixture ==='"),
            );
        }
        write_executable(&ssh, &shim);
        let selection = match scenario {
            "invalid-option" => "2",
            "not-selected" => "0",
            _ => "1",
        };
        let restic = match scenario {
            "missing-input" => "",
            "newline-input" => "C:\\tools\ninvalid",
            _ => r"C:\tools café owner's $value;`literal`\restic.exe",
        };
        let output = run_native_receipt_driver(
            &temp,
            &scp,
            &scp_log,
            &ssh,
            &ssh_log,
            &[
                ("JOURNAL_WIN_CI_RUN_BACKUP", selection),
                ("SOLSTONE_NATIVE_RESTIC", restic),
                ("SOLSTONE_NATIVE_RCLONE", r"C:\tools café\rclone.exe"),
            ],
        );
        assert_eq!(
            output.status.success(),
            scenario == "valid",
            "{scenario}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        if scenario == "valid" {
            let forwarded = fs::read_to_string(&ssh_log).expect("forwarded command");
            assert!(forwarded.contains(r"$env:SOLSTONE_NATIVE_RESTIC = 'C:\tools café owner''s $value;`literal`\restic.exe'"));
            assert!(
                String::from_utf8_lossy(&output.stdout).contains("backup_evidence=executed/pass")
            );
        }
        if matches!(
            scenario,
            "invalid-option" | "missing-input" | "newline-input"
        ) {
            assert!(
                !scp_log.exists(),
                "invalid selection must refuse before transfer"
            );
            assert!(
                !ssh_log.exists(),
                "invalid selection must refuse before host execution"
            );
        }
    }
}

#[test]
fn ci_full_prep_acquires_catalog_inputs_once_and_gates_never() {
    let temp = TempDir::new("ci-catalog-inputs-graph");
    let root = &temp.path;
    let system = if cfg!(target_os = "macos") {
        "Darwin"
    } else {
        "Linux"
    };
    let arch = String::from_utf8(
        Command::new("/usr/bin/uname")
            .arg("-m")
            .output()
            .expect("inspect fixture host architecture")
            .stdout,
    )
    .expect("host architecture is UTF-8");
    write_host_makefile(root, system, arch.trim());
    let expected_target = if cfg!(target_os = "macos") {
        "macos-arm64"
    } else if matches!(arch.trim(), "aarch64" | "arm64") {
        "linux-aarch64"
    } else {
        "linux-x86_64"
    };

    let run_make_dry = |gate: &str| -> String {
        let mut command = Command::new("make");
        command.arg("-n").arg(gate).current_dir(root);
        isolate_local_ci_fixture(&mut command);
        let output = command.output().expect("run make -n");
        assert!(
            output.status.success(),
            "make -n {gate} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stdout).to_string()
    };

    let prep_stdout = run_make_dry("ci-full-prep");
    let prep_matches: Vec<&str> = prep_stdout
        .lines()
        .filter(|line| line.contains("acquire catalog-inputs"))
        .collect();
    assert_eq!(
        prep_matches.len(),
        1,
        "ci-full-prep must invoke acquire catalog-inputs exactly once, got: {prep_matches:?}"
    );
    let expected_cmd = format!("acquire catalog-inputs --target {expected_target}");
    assert!(
        prep_matches[0].contains(&expected_cmd),
        "ci-full-prep invocation {:?} must contain {expected_cmd:?}",
        prep_matches[0]
    );

    for gate in ["ci", "ci-full", "ci-contained"] {
        let gate_stdout = run_make_dry(gate);
        let gate_matches: Vec<&str> = gate_stdout
            .lines()
            .filter(|line| line.contains("acquire catalog-inputs"))
            .collect();
        assert_eq!(
            gate_matches.len(),
            0,
            "{gate} must not invoke acquire catalog-inputs, got: {gate_matches:?}"
        );
    }
}

#[test]
fn sync_win_host_shallow_packs_clean_extractable_single_commit_and_cleans_up() {
    // Include space and '%' in the repo path to verify POSIX file:// URI encoding.
    let temp = windows_transport_fixture("sync shallow 50%path");
    // Match the real repository's gitignore for target/ so pinned-mode status temp files are ignored.
    fs::write(temp.path.join(".gitignore"), b"target/\n").expect("write .gitignore");
    for args in [
        &["add", ".gitignore"][..],
        &["commit", "-q", "-m", "ignore target"][..],
    ] {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(&temp.path)
                .status()
                .expect("git commit .gitignore")
                .success()
        );
    }
    let head = String::from_utf8(
        Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(&temp.path)
            .output()
            .expect("git rev-parse HEAD")
            .stdout,
    )
    .expect("utf8 head")
    .trim()
    .to_owned();

    // Keep mock shims and captured output outside the clean git repo.
    let harness = TempDir::new("sync-shallow-harness");
    fs::create_dir_all(harness.path.join(".git")).expect("create harness shim dir");
    let (scp_bad, scp_bad_log) = write_transport_scp_shim(&harness);
    let bad = Command::new("sh")
        .arg("scripts/sync-win-host.sh")
        .current_dir(&temp.path)
        .env("WIN_REMOTE_HOST", "fake@example.invalid")
        .env("WIN_SYNC_SHALLOW", "yes")
        .env("SCP", &scp_bad)
        .env("SOLSTONE_SCP_LOG", &scp_bad_log)
        .output()
        .expect("run invalid shallow sync");
    assert!(!bad.status.success());
    assert!(!scp_bad_log.exists());

    // Capture the uploaded tar artifact so we can extract and verify it.
    let captured_tar = harness.path.join("captured-shallow.tar");
    let capture_scp = harness.path.join("capture-scp");
    write_executable(
        &capture_scp,
        "#!/bin/sh\nset -eu\nwhile [ \"$#\" -gt 2 ]; do shift; done\ncase \"$2\" in\n  *:sjbuild.shallow.tar) cp \"$1\" \"$SOLSTONE_CAPTURED_TAR\" ;;\nesac\n",
    );

    let out = Command::new("sh")
        .arg("scripts/sync-win-host.sh")
        .current_dir(&temp.path)
        .env("WIN_REMOTE_HOST", "fake@example.invalid")
        .env("EXPECTED_WIN_COMMIT", &head)
        .env("WIN_SYNC_SHALLOW", "1")
        .env("SCP", &capture_scp)
        .env("SOLSTONE_CAPTURED_TAR", &captured_tar)
        .output()
        .expect("run shallow sync");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "shallow sync failed:\n{stdout}\n{stderr}"
    );
    assert!(
        stdout.contains(&format!("SYNC_WIN_HOST_OK commit={head} "))
            && stdout.contains("remote=sjbuild.shallow.tar")
            && stdout.contains("format=shallow"),
        "unexpected shallow marker: {stdout}"
    );
    assert!(captured_tar.is_file(), "shallow tar was not transferred");

    // Extract into a fresh checkout, simulating Windows sj-ci.cmd.
    let extract = TempDir::new("sync-shallow-extract");
    let git_dir = extract.path.join(".git");
    fs::create_dir(&git_dir).expect("create .git");
    let untar = Command::new("tar")
        .args(["-xf"])
        .arg(&captured_tar)
        .arg("-C")
        .arg(&git_dir)
        .status()
        .expect("untar shallow repo");
    assert!(untar.success());
    for args in [
        &["config", "core.bare", "false"][..],
        &["config", "core.autocrlf", "false"][..],
        &["checkout", "-f", "--detach", "refs/heads/__sjwsync"][..],
        &["update-ref", "-d", "refs/heads/__sjwsync"][..],
    ] {
        let st = Command::new("git")
            .args(args)
            .current_dir(&extract.path)
            .status()
            .expect("git restore extracted shallow repo");
        assert!(st.success(), "git {args:?} failed");
    }
    let extracted_head = String::from_utf8(
        Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(&extract.path)
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    assert_eq!(extracted_head.trim(), head);
    let extracted_tags = String::from_utf8(
        Command::new("git")
            .args(["tag", "-l"])
            .current_dir(&extract.path)
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    assert!(extracted_tags.trim().is_empty());

    // Running WIN_SYNC_SHALLOW=1 FROM the already depth-1 shallow repo (matching
    // snapshot_source(..., shallow=True)) must also succeed, including in dirty stash mode.
    fs::write(
        extract.path.join("core/Cargo.lock"),
        b"version = 4\n# dirty\n",
    )
    .unwrap();
    let captured_dirty = extract.path.join("target/captured-dirty.tar");
    fs::create_dir_all(extract.path.join("target")).unwrap();
    let dirty_out = Command::new("sh")
        .arg("scripts/sync-win-host.sh")
        .current_dir(&extract.path)
        .env("WIN_REMOTE_HOST", "fake@example.invalid")
        .env("WIN_SYNC_SHALLOW", "1")
        .env("SCP", &capture_scp)
        .env("SOLSTONE_CAPTURED_TAR", &captured_dirty)
        .output()
        .expect("run dirty shallow sync from shallow repo");
    assert!(
        dirty_out.status.success(),
        "dirty shallow sync failed: {}",
        String::from_utf8_lossy(&dirty_out.stderr)
    );
    assert!(captured_dirty.is_file());

    // Injected SCP failure must clean up all temporary bare dirs and tar files.
    let failing_scp = temp.path.join(".git/fail-scp");
    write_executable(&failing_scp, "#!/bin/sh\nexit 17\n");
    let fail_out = Command::new("sh")
        .arg("scripts/sync-win-host.sh")
        .current_dir(&temp.path)
        .env("WIN_REMOTE_HOST", "fake@example.invalid")
        .env("WIN_SYNC_SHALLOW", "1")
        .env("SCP", &failing_scp)
        .output()
        .expect("run failing scp shallow sync");
    assert!(!fail_out.status.success());
    let leftovers: Vec<_> = fs::read_dir(temp.path.join("target"))
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|name| name.starts_with("win-host-ci.shallow"))
        .collect();
    assert!(leftovers.is_empty(), "leaked shallow temps: {leftovers:?}");
}

#[test]
fn win_host_ci_forwards_shallow_format_and_preserves_train_adjacency() {
    let valid = native_receipt_scenarios()
        .into_iter()
        .find(|scenario| scenario.name == "valid")
        .expect("positive receipt fixture");
    let temp = windows_transport_fixture("windows-full-shallow-train");
    let (scp, scp_log) = write_transport_scp_shim(&temp);
    let (ssh, ssh_log) = write_native_receipt_ssh_shim(&temp, &valid);

    let bad = run_native_receipt_driver(
        &temp,
        &scp,
        &scp_log,
        &ssh,
        &ssh_log,
        &[("WIN_SYNC_SHALLOW", "2")],
    );
    assert!(!bad.status.success());
    assert!(!scp_log.exists() && !ssh_log.exists());

    let out = run_native_receipt_driver(
        &temp,
        &scp,
        &scp_log,
        &ssh,
        &ssh_log,
        &[
            ("WIN_SYNC_SHALLOW", "1"),
            ("SOLPBC_WINBUILD_TRAIN", "release-train-sample"),
        ],
    );
    assert!(
        out.status.success(),
        "shallow full driver failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let forwarded = fs::read_to_string(&ssh_log).expect("read ssh log");
    assert!(forwarded.contains("$env:JOURNAL_WIN_CI_SYNC_FORMAT = 'shallow'\n"));
    assert!(
        forwarded.contains(
            "$env:SOLPBC_WINBUILD_TRAIN = 'release-train-sample'\n$env:EXPECTED_JOURNAL_COMMIT = "
        ),
        "train/commit adjacency broken: {forwarded}"
    );
}

#[test]
fn win_host_ci_landing_validates_inputs_forwarding_locks_and_receipts() {
    let temp = windows_transport_fixture("windows-landing-driver");
    let (scp, scp_log) = write_transport_scp_shim(&temp);
    let ssh = temp.path.join(".git/landing-ssh-shim");
    let ssh_log = temp.path.join(".git/landing-ssh.log");
    write_executable(
        &ssh,
        r#"#!/bin/sh
set -eu
printf '%s\n' "$*" >> "$SOLSTONE_SSH_LOG"
snapshot_sha=$(sed -n 's/^  "commit": "\([0-9a-f]*\)",$/\1/p' target/win-host-ci-source-binding.json)
cargo_lock_sha256=$(sed -n 's/^  "cargo_lock_sha256": "\([0-9a-f]*\)"$/\1/p' target/win-host-ci-source-binding.json)
case "${SOLSTONE_LANDING_SCENARIO:-valid}" in
  valid)
    printf 'JOURNAL_WIN_CI_HEAD=%s\n' "$snapshot_sha"
    printf 'JOURNAL_WIN_CI_CARGO_LOCK_SHA256=%s\n' "$cargo_lock_sha256"
    printf 'JOURNAL_WIN_CI_LANDING_PACKAGES=%s\n' "solstone-core-journal-config,solstone-core-time"
    printf 'JOURNAL_WIN_CI_LANDING_TESTS_PASSED=12\n'
    if [ -n "${SOLSTONE_EXPECT_FILTER:-}" ]; then
      printf 'JOURNAL_WIN_CI_TEST_FILTER=%s\n' "$SOLSTONE_EXPECT_FILTER"
    fi
    printf '=== JOURNAL_WIN_CI_LANDING_OK: fixture ===\n'
    ;;
  spoof-full)
    printf 'JOURNAL_WIN_CI_HEAD=%s\n' "$snapshot_sha"
    printf 'JOURNAL_WIN_CI_CARGO_LOCK_SHA256=%s\n' "$cargo_lock_sha256"
    printf 'JOURNAL_WIN_CI_LANDING_PACKAGES=%s\n' "solstone-core-time"
    printf 'JOURNAL_WIN_CI_LANDING_TESTS_PASSED=5\n'
    printf '=== JOURNAL_WIN_CI_OK: spoofed ===\n'
    printf '=== JOURNAL_WIN_CI_LANDING_OK: fixture ===\n'
    ;;
  zero-tests)
    printf 'JOURNAL_WIN_CI_HEAD=%s\n' "$snapshot_sha"
    printf 'JOURNAL_WIN_CI_CARGO_LOCK_SHA256=%s\n' "$cargo_lock_sha256"
    printf 'JOURNAL_WIN_CI_LANDING_PACKAGES=%s\n' "solstone-core-time"
    printf 'JOURNAL_WIN_CI_LANDING_TESTS_PASSED=0\n'
    printf '=== JOURNAL_WIN_CI_LANDING_OK: fixture ===\n'
    ;;
  post-ok)
    printf 'JOURNAL_WIN_CI_HEAD=%s\n' "$snapshot_sha"
    printf 'JOURNAL_WIN_CI_CARGO_LOCK_SHA256=%s\n' "$cargo_lock_sha256"
    printf 'JOURNAL_WIN_CI_LANDING_TESTS_PASSED=5\n'
    printf '=== JOURNAL_WIN_CI_LANDING_OK: fixture ===\n'
    printf 'JOURNAL_WIN_CI_LANDING_PACKAGES=%s\n' "solstone-core-time"
    ;;
  duplicate-head)
    printf 'JOURNAL_WIN_CI_HEAD=%s\n' "$snapshot_sha"
    printf 'JOURNAL_WIN_CI_HEAD=%s\n' "$snapshot_sha"
    printf 'JOURNAL_WIN_CI_CARGO_LOCK_SHA256=%s\n' "$cargo_lock_sha256"
    printf 'JOURNAL_WIN_CI_LANDING_PACKAGES=%s\n' "solstone-core-time"
    printf 'JOURNAL_WIN_CI_LANDING_TESTS_PASSED=5\n'
    printf '=== JOURNAL_WIN_CI_LANDING_OK: fixture ===\n'
    ;;
  stopped)
    printf 'ERROR: Windows landing test package::solstone-core-time failed (exit 101)\n'
    kill -TERM "$PPID"
    ;;
esac
"#,
    );

    let run_landing = |extra: &[(&str, &str)]| {
        let _ = fs::remove_file(&scp_log);
        let _ = fs::remove_file(&ssh_log);
        Command::new("sh")
            .arg("scripts/win-host-ci-landing.sh")
            .current_dir(&temp.path)
            .env("WIN_REMOTE_HOST", "fake@example.invalid")
            .env("SCP", &scp)
            .env("SSH", &ssh)
            .env("SOLSTONE_SCP_LOG", &scp_log)
            .env("SOLSTONE_SSH_LOG", &ssh_log)
            .env("PATH", fixture_path(&temp.path.join("scripts")))
            .envs(extra.iter().copied())
            .output()
            .expect("run win-host-ci-landing.sh")
    };

    // Positive filtered run: canonicalizes unsorted/duplicate package list, forwards REFS/OWNER/FILTER/SHALLOW.
    let ok = run_landing(&[
        (
            "WIN_CI_PACKAGES",
            "solstone-core-time,solstone-core-journal-config,solstone-core-time",
        ),
        ("WIN_CI_TEST_FILTER", "parse::utc"),
        ("WIN_SYNC_SHALLOW", "1"),
        ("SOLSTONE_JOURNAL_WIN_REFS_ROOT", "R:\\"),
        ("SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT", "journalbuild"),
        ("SOLSTONE_EXPECT_FILTER", "parse::utc"),
    ]);
    let ok_stdout = String::from_utf8_lossy(&ok.stdout);
    assert!(
        ok.status.success(),
        "valid landing failed:\n{ok_stdout}\n{}",
        String::from_utf8_lossy(&ok.stderr)
    );
    assert!(ok_stdout.contains("JOURNAL_WIN_HOST_CI_LANDING_VERIFIED "));
    assert!(!ok_stdout.contains("JOURNAL_WIN_HOST_CI_VERIFIED"));
    assert!(ok_stdout.contains("packages=solstone-core-journal-config,solstone-core-time"));
    assert!(ok_stdout.contains("tests_passed=12"));
    assert!(ok_stdout.contains("test_filter=parse::utc"));
    let forwarded = fs::read_to_string(&ssh_log).expect("ssh log");
    assert!(forwarded.contains("$env:JOURNAL_WIN_CI_MODE = 'landing'"));
    assert!(forwarded.contains("$env:JOURNAL_WIN_CI_SYNC_FORMAT = 'shallow'"));
    assert!(forwarded.contains("$env:JOURNAL_WIN_CI_TEST_FILTER = 'parse::utc'"));
    assert!(forwarded.contains("$env:SOLSTONE_JOURNAL_WIN_REFS_ROOT = 'R:\\'"));
    assert!(forwarded.contains("$env:SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT = 'journalbuild'"));
    // Verify lock file naming matches win-host-ci.sh.
    assert!(ok_stdout.contains("solstone-journal-win-host-ci.fake_example.invalid.lock"));
    assert!(ok_stdout.contains("solstone-journal-win-host-ci.lock"));

    // Negative receipt cases.
    for scenario in ["spoof-full", "zero-tests", "post-ok", "duplicate-head"] {
        let bad = run_landing(&[
            ("WIN_CI_PACKAGES", "solstone-core-time"),
            ("SOLSTONE_LANDING_SCENARIO", scenario),
        ]);
        assert!(
            !bad.status.success(),
            "scenario {scenario} unexpectedly passed"
        );
    }

    // Stopped while the box is still running, and signalled again during the
    // cleanup: what the box printed so far is shown once, and nothing is left.
    let signalling = temp.path.join(".git/signalling-shims");
    fs::create_dir(&signalling).expect("create signalling shim directory");
    write_executable(
        &signalling.join("cat"),
        "#!/bin/sh\nkill -TERM \"$PPID\"\nPATH=/usr/bin:/bin exec cat \"$@\"\n",
    );
    let path = format!(
        "{}:{}",
        signalling.display(),
        fixture_path(&temp.path.join("scripts"))
    );
    let stopped = run_landing(&[
        ("WIN_CI_PACKAGES", "solstone-core-time"),
        ("SOLSTONE_LANDING_SCENARIO", "stopped"),
        ("PATH", &path),
    ]);
    let stopped_stdout = String::from_utf8_lossy(&stopped.stdout);
    assert_eq!(stopped.status.code(), Some(143), "{stopped_stdout}");
    assert_eq!(
        stopped_stdout
            .matches("package::solstone-core-time failed")
            .count(),
        1,
        "{stopped_stdout}"
    );
    let captures = fs::read_dir(temp.path.join("target"))
        .expect("read target")
        .map(|entry| entry.expect("target entry").file_name())
        .filter(|name| {
            name.to_string_lossy()
                .starts_with("win-host-ci-landing.ssh")
        })
        .collect::<Vec<_>>();
    assert!(captures.is_empty(), "{captures:?}");

    // Unsafe input injection refused before scp/ssh.
    for (k, v) in [
        ("WIN_CI_PACKAGES", "solstone-core-time'; rm -rf /"),
        ("WIN_CI_TEST_FILTER", "foo'; $(whoami)"),
        ("SOLSTONE_JOURNAL_WIN_REFS_ROOT", "R:\\'; exit 0"),
        ("SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT", "bad user"),
    ] {
        let mut envs = vec![("WIN_CI_PACKAGES", "solstone-core-time")];
        if k == "WIN_CI_PACKAGES" {
            envs[0] = (k, v);
        } else {
            envs.push((k, v));
        }
        let bad = run_landing(&envs);
        assert!(!bad.status.success(), "unsafe {k}={v} accepted");
        assert!(
            !scp_log.exists() && !ssh_log.exists(),
            "unsafe {k} reached transport"
        );
    }
}

#[test]
fn makefile_check_standalone_lockfiles_enforces_partition_guards() {
    let makefile = repo_root().join("Makefile");
    assert!(
        makefile.is_file(),
        "missing Makefile at {}",
        makefile.display()
    );

    let git = |dir: &Path, args: &[&str]| {
        let out = Command::new("git")
            .current_dir(dir)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .args(args)
            .output()
            .expect("run git");
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
    };
    let run_make = |dir: &Path, fixture_policies: &str| {
        Command::new("make")
            .current_dir(dir)
            .arg("-f")
            .arg(&makefile)
            .arg("check-standalone-lockfiles")
            .arg("STANDALONE_LOCK_MANIFESTS=")
            .arg(format!("BUNDLED_FIXTURE_LOCK_POLICIES={fixture_policies}"))
            .output()
            .expect("run make")
    };

    let tmp = TempDir::new("standalone-lockfiles-partition");
    let dir = &tmp.path;
    git(dir, &["init", "--initial-branch=main"]);
    fs::create_dir_all(dir.join("fixtures")).expect("mkdir");
    fs::write(dir.join("fixtures/regorus-Cargo.lock"), "version = 4\n").expect("write lock");
    fs::write(dir.join("policy.toml"), "[advisories]\nignore = []\n").expect("write policy");
    git(dir, &["add", "fixtures/regorus-Cargo.lock", "policy.toml"]);
    git(dir, &["commit", "-m", "init"]);

    // 1. Exact listed fixture lock + policy passes.
    let ok = run_make(dir, "fixtures/regorus-Cargo.lock:policy.toml");
    assert!(
        ok.status.success(),
        "expected pass: stdout={} stderr={}",
        String::from_utf8_lossy(&ok.stdout),
        String::from_utf8_lossy(&ok.stderr)
    );

    // 2. Unlisted tracked prefixed foo-Cargo.lock fails.
    fs::write(dir.join("foo-Cargo.lock"), "version = 4\n").expect("write");
    git(dir, &["add", "foo-Cargo.lock"]);
    let res = run_make(dir, "fixtures/regorus-Cargo.lock:policy.toml");
    assert!(
        !res.status.success(),
        "expected unlisted foo-Cargo.lock to fail"
    );
    git(dir, &["rm", "-f", "foo-Cargo.lock"]);

    // 3. Unlisted tracked lowercase foo-cargo.lock fails.
    fs::write(dir.join("foo-cargo.lock"), "version = 4\n").expect("write");
    git(dir, &["add", "foo-cargo.lock"]);
    let res = run_make(dir, "fixtures/regorus-Cargo.lock:policy.toml");
    assert!(
        !res.status.success(),
        "expected unlisted foo-cargo.lock to fail"
    );
    git(dir, &["rm", "-f", "foo-cargo.lock"]);

    // 4. Fixture lock with adjacent Cargo.toml fails.
    fs::write(dir.join("fixtures/Cargo.toml"), "[package]\nname = \"x\"\n").expect("write");
    let res = run_make(dir, "fixtures/regorus-Cargo.lock:policy.toml");
    assert!(
        !res.status.success(),
        "expected adjacent Cargo.toml to fail"
    );
    fs::remove_file(dir.join("fixtures/Cargo.toml")).expect("rm");

    // 5. Missing/untracked fixture lock fails.
    let res = run_make(dir, "fixtures/missing-Cargo.lock:policy.toml");
    assert!(
        !res.status.success(),
        "expected missing fixture lock to fail"
    );
}

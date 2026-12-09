@echo off
:: SPDX-License-Identifier: AGPL-3.0-only
:: Copyright (c) 2026 sol pbc
::
:: First native Windows journal gate. It proves the source-bound MSVC transport,
:: the portable journal substrate, and the registry-selected Windows integration suites.
:: The ordinary-owner inventory control is mandatory; backup stays opt-in. win-host-ci
:: turns on the Cloud Files registration test unless the caller sets it to 0.
:: The mandatory native receipt children prove NTFS and ReFS publication and
:: stale-heartbeat cleanup. Their source-originated output is captured and
:: validated from child logs; the runner never synthesizes receipt markers.
:: Keep this runner CRLF-materialized: cmd.exe label calls fail on LF-only rewrites.
setlocal enableextensions
if /i "%JOURNAL_WIN_CI_MODE%"=="landing" ( echo ERROR: JOURNAL_WIN_CI_MODE=landing requires updated sj-ci.cmd routing to scripts\win-ci-landing.cmd & exit /b 1 )
cd /d "%~dp0.." || exit /b 1

set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
:: Match the lean code/full CI profile on fresh native hosts. These settings
:: omit incremental caches and debugger symbols; optimization, debug assertions,
:: package features and the selected test population remain unchanged. Pin here
:: because the invoking Make environment does not cross the SSH boundary.
set "CARGO_INCREMENTAL=0"
set "CARGO_PROFILE_DEV_DEBUG=0"
set "CARGO_BUILD_TARGET=x86_64-pc-windows-msvc"
set "CARGO_ENCODED_RUSTFLAGS=-Ctarget-feature=+crt-static"
set "RUSTFLAGS="
if not defined EXPECTED_JOURNAL_COMMIT ( echo ERROR: EXPECTED_JOURNAL_COMMIT is required; rerun through win-host-ci & exit /b 1 )
if not defined EXPECTED_JOURNAL_CARGO_LOCK_SHA256 ( echo ERROR: EXPECTED_JOURNAL_CARGO_LOCK_SHA256 is required; rerun through win-host-ci & exit /b 1 )
if not defined SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT ( echo ERROR: SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT is required; rerun through win-host-ci & exit /b 1 )
powershell -NoProfile -Command "if ($env:EXPECTED_JOURNAL_COMMIT -notmatch '^[0-9a-f]{40}$' -or $env:EXPECTED_JOURNAL_CARGO_LOCK_SHA256 -notmatch '^[0-9a-f]{64}$') { exit 1 }" || ( echo ERROR: source-binding values must be lowercase full commit and SHA-256 hex; rerun through win-host-ci & exit /b 1 )

call :verify_source_binding || exit /b 1

if not defined JOURNAL_WIN_CI_RUN_BACKUP set "JOURNAL_WIN_CI_RUN_BACKUP=0"
powershell -NoProfile -Command "if ($env:JOURNAL_WIN_CI_RUN_BACKUP -cnotmatch '^[01]$') { exit 1 }" || ( echo ERROR: JOURNAL_WIN_CI_RUN_BACKUP must be 0 or 1 & exit /b 1 )
set "JOURNAL_WIN_CI_BACKUP_EVIDENCE=not-run"

if not defined JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST set "JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST=0"
powershell -NoProfile -Command "if ($env:JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST -notmatch '^[01]$') { exit 1 }" || ( echo ERROR: JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST must be 0 or 1; rerun through win-host-ci & exit /b 1 )
set "JOURNAL_WIN_CI_CLOUD_SYNC_EVIDENCE=skipped"

if not defined JOURNAL_WIN_CI_RUN_RFDETR set "JOURNAL_WIN_CI_RUN_RFDETR=0"
powershell -NoProfile -Command "if ($env:JOURNAL_WIN_CI_RUN_RFDETR -cnotmatch '^[01]$') { exit 1 }" || ( echo ERROR: JOURNAL_WIN_CI_RUN_RFDETR must be 0 or 1 & exit /b 1 )

if not defined JOURNAL_WIN_CI_RUN_ONNX_BINDING set "JOURNAL_WIN_CI_RUN_ONNX_BINDING=0"
powershell -NoProfile -Command "if ($env:JOURNAL_WIN_CI_RUN_ONNX_BINDING -cnotmatch '^[01]$') { exit 1 }" || ( echo ERROR: JOURNAL_WIN_CI_RUN_ONNX_BINDING must be 0 or 1 & exit /b 1 )

if not defined SOLSTONE_JOURNAL_WIN_REFS_ROOT ( echo ERROR: SOLSTONE_JOURNAL_WIN_REFS_ROOT is required for mandatory ReFS receipts; rerun through win-host-ci & exit /b 1 )
powershell -NoProfile -Command "if ($env:SOLSTONE_JOURNAL_WIN_REFS_ROOT -notmatch '^[A-Za-z]:[\\/][A-Za-z0-9_. ()\\/:=-]*$') { exit 1 }" || ( echo ERROR: SOLSTONE_JOURNAL_WIN_REFS_ROOT must be a safe absolute Windows path; rerun through win-host-ci & exit /b 1 )

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" ( echo ERROR: vswhere not found at "%VSWHERE%" & exit /b 1 )
set "VSINSTALL="
for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSINSTALL=%%i"
if not defined VSINSTALL ( echo ERROR: VS Build Tools with VC.Tools.x86.x64 not found & exit /b 1 )
call "%VSINSTALL%\VC\Auxiliary\Build\vcvarsall.bat" x64 >nul || ( echo ERROR: vcvarsall failed & exit /b 1 )

:: The vendored FFmpeg build's `sh`/`make`-driven configure needs a POSIX
:: shell, GNU make and an x86 assembler, and `bindgen` needs libclang to read
:: FFmpeg's headers; this box carries none of the four ambiently
:: (core\distribution\builder-inputs.toml's own comment: "the native host has
:: MSVC, but deliberately does not carry MSYS2/GNU make, NASM ... as ambient
:: build state"). Exactly one step of this gate compiles FFmpeg -- the
:: runtime-component receipt near the end -- so a cache-miss run without them
:: fails after the whole gate has already run. Staging happens here instead.
::
:: `solstone-distribution acquire ffmpeg-windows-tools` fetches the four pinned
:: archives from this checkout's own pin table and sha256-verifies every byte it
:: writes, the same fetch path the controlled producer uses. An archive already
:: present with the right digest is kept, so a persistent box downloads each one
:: once. The bootstrap below re-verifies them against the same pins, stages them
:: the way core\distribution\windows-produce.ps1 does, and proves in this run's
:: own environment that sh, make and nasm resolve to the staged copies while cl
:: and link still resolve to the host toolchain. Nothing is written to this
:: box's persistent PATH: registry environment changes made through an SSH
:: session are not picked up by a later SSH session here.
:: Acquire the complete lockfile before compilation, rather than discovering
:: a missing dependency late in a native suite on a fresh build host.
call :phase fetch
echo === cargo fetch --locked (complete dependency graph) ===
cargo fetch --manifest-path core\Cargo.toml --locked || exit /b 1
cargo metadata --manifest-path core\Cargo.toml --locked --offline --all-features --filter-platform x86_64-pc-windows-msvc --format-version 1 >nul || exit /b 1

call :phase distribution
echo === cargo build --locked (distribution recorder for the FFmpeg toolchain bootstrap) ===
cargo build --manifest-path core\Cargo.toml --locked -p solstone-core-distribution --bin solstone-distribution || exit /b 1
call :phase payload-early
echo === cargo test --locked (early Windows payload sanity) ===
call :run_exact_integration "solstone-core-distribution" "windows_payload" "signed_windows_payload_is_complete_and_refuses_mutation" "test-fixture-pin" || exit /b 1
call :run_exact_integration "solstone-core-distribution" "windows_payload" "windows_component_evidence_error_conditions" "test-fixture-pin" || exit /b 1
call :run_exact_integration "solstone-core-distribution" "windows_payload" "windows_component_evidence_happy_path" "test-fixture-pin" || exit /b 1

if not defined JOURNAL_WIN_CI_FFMPEG_TOOLS_ROOT set "JOURNAL_WIN_CI_FFMPEG_TOOLS_ROOT=%USERPROFILE%\sj-ffmpeg-tools"
if not defined JOURNAL_WIN_CI_FFMPEG_INPUT_ROOT set "JOURNAL_WIN_CI_FFMPEG_INPUT_ROOT=%JOURNAL_WIN_CI_FFMPEG_TOOLS_ROOT%\inputs"
set "JOURNAL_WIN_CI_FFMPEG_ENV=core\target\journal-win-ci-ffmpeg-environment-%RANDOM%%RANDOM%.cmd"
call :phase tools-acquire
echo === acquiring the pinned FFmpeg build toolchain ===
core\target\x86_64-pc-windows-msvc\debug\solstone-distribution.exe acquire ffmpeg-windows-tools --dest "%JOURNAL_WIN_CI_FFMPEG_INPUT_ROOT%" || ( echo ERROR: pinned FFmpeg build toolchain acquisition failed & exit /b 1 )
call :phase tools-stage
echo === staging the pinned FFmpeg build toolchain ===
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-ffmpeg-tools.ps1 -Mode stage -RepositoryRoot "%CD%" -ToolsRoot "%JOURNAL_WIN_CI_FFMPEG_TOOLS_ROOT%" -InputRoot "%JOURNAL_WIN_CI_FFMPEG_INPUT_ROOT%" -Recorder "%CD%\core\target\x86_64-pc-windows-msvc\debug\solstone-distribution.exe" -EnvironmentScript "%CD%\%JOURNAL_WIN_CI_FFMPEG_ENV%" || ( echo ERROR: pinned FFmpeg build toolchain staging failed & exit /b 1 )
call "%JOURNAL_WIN_CI_FFMPEG_ENV%" || ( echo ERROR: staged FFmpeg build toolchain environment could not be applied & exit /b 1 )
del /q "%JOURNAL_WIN_CI_FFMPEG_ENV%" >nul 2>&1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-ffmpeg-tools.ps1 -Mode assert -RepositoryRoot "%CD%" -ToolsRoot "%JOURNAL_WIN_CI_FFMPEG_TOOLS_ROOT%" || ( echo ERROR: staged FFmpeg build toolchain did not verify in this run's environment & exit /b 1 )

:: Check every workspace library and binary test target for this target before
:: running anything, and keep going, so a test that does not compile on Windows
:: is reported here, every one at once, rather than wherever a later leg first
:: builds it. The excluded packages are the ONNX-linked ones make ci excludes.
call :phase compile
echo === cargo check --locked --keep-going (every library and binary test target) ===
cargo check --manifest-path core\Cargo.toml --locked --workspace --exclude solstone-core-speakers-analyze --exclude solstone-core-speakers-onnx --exclude solstone-core-vad-analyze --lib --bins --profile test --keep-going || exit /b 1

:: Build the portable substrate and CI runner, then run Windows clippy before
:: test prebuild so Windows-only lint fails fast.
echo === cargo build --locked (portable journal substrate and CI runner) ===
cargo build --manifest-path core\Cargo.toml --locked -p solstone-core-journal -p solstone-core-journal-config -p solstone-core-journal-io -p solstone-core-system -p solstone-core-win-owner-rail -p solstone-core-repository-contracts -p solstone-core-vulkan-probe --lib --bin solstone-system-test-child --bin solstone-core-win-owner-rail --bin solstone-ci --bin solstone-core-vulkan-probe || exit /b 1
call :phase lint
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-clippy.ps1 -Runner "%CD%\core\target\x86_64-pc-windows-msvc\debug\solstone-ci.exe" || exit /b 1

call :phase prebuild
set "JOURNAL_WIN_CI_BATCH_INDEX=core\target\win-ci-batch-index.json"
del /q "%JOURNAL_WIN_CI_BATCH_INDEX%" >nul 2>&1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-batch.ps1 -Mode build -CmdPath scripts\win-ci.cmd -IndexPath "%JOURNAL_WIN_CI_BATCH_INDEX%" || exit /b 1

echo === native restic owner-filename round trip ===
call :run_exact_library "solstone-core-backup-runtime" "engine::copy_tests::real_restic_preserves_owner_names_and_excludes_operational_secrets" "full-tests" "ignored" || exit /b 1
echo === cargo test --locked (portable archive owner filenames) ===
call :run_exact_library "solstone-core-journal-archive" "windows_source::tests::windows_export_preserves_owner_names_and_credentials" || exit /b 1
call :run_exact_integration "solstone-core-import-sources" "source_archive_contracts" "archive_merge::portable_export_and_merge_preserve_colliding_owner_names" || exit /b 1

call :phase portable
echo === cargo test --locked (retention architecture contract) ===
call :run_suite "solstone-core-retention" "test" "architecture" "" "" || exit /b 1
call :run_exact_library "solstone-core-installed-payload" "pin::stock_fixture_tests::stock_minisign_package_and_malformed_comment_signatures" "test-fixture-pin" || exit /b 1
echo === cargo test --locked (the Windows journal app) ===
call :run_suite "solstone-core-journal-app" "bin" "journal-app" "" "" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "setup_receiver::native_tests::prepared_receiver_reads_real_resources_and_guards_launch" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "setup_receiver::native_tests::prepared_receiver_refuses_real_directory_junctions" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::package_admission::tests::production_metadata_and_namespace_duplicates" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::full_tests::a_sibling_package_streams_to_disk_and_reports_progress" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::redirect_is_refused_before_contacting_its_destination" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::full_tests::rejections_for_unsigned_wrong_key_tampered_and_mismatch" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::full_tests::bad_zip_shapes_signed_refuse_through_download" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::full_tests::manager_reauthenticates_before_helper_extraction" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::full_tests::partial_links_and_sidecar_failure_preserve_prior_pending" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::full_tests::manager_check_skips_unsigned_cached_delta_base" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::full_tests::directory_feed_signed_admits_unsigned_refuses" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::full_tests::cached_bad_final_preflight_and_preservation_of_other" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::full_tests::apply_failure_and_spawn_verified_helper_argv_inspection" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::full_tests::delta_rejections_and_plan_clearing" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "update::tests::full_tests::non_plain_filename_does_not_delete_outside_packages_dir" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core-journal-app" "journal-app" "convey::tests::full_tests::a_slow_setup_answer_still_reaches_home" "full-tests" || exit /b 1
echo === cargo test --locked (Windows local thinking runtime) ===
rem solstone-core-vulkan-probe built in the unified substrate cargo build above.
call :run_suite "solstone-core-vulkan-probe" "bin" "solstone-core-vulkan-probe" "" "" || exit /b 1
call :run_suite "solstone-core-callosum" "lib" "" "full-tests" "windows_native_tests" || exit /b 1
call :run_suite "solstone-core-system" "lib" "" "full-tests" "provider_runtime" || exit /b 1
echo === cargo test --locked (late material reaches an old or finished day) ===
call :run_exact_library "solstone-core-think-cli" "planner::tests::discovery_reaches_old_segments_and_never_queues_their_day_first" || exit /b 1
call :run_exact_library "solstone-core-think-cli" "planner::owner_ask_tests::an_experience_ask_is_ranked_and_started_until_its_own_story_is_current" "full-tests" || exit /b 1
call :run_suite "solstone-core-local" "lib" "" "full-tests" "" || exit /b 1
call :run_exact_library "solstone-core-generate-wire" "confidential::tests::nvattest_directory_refuses_config_outside_an_installed_windows_package" || exit /b 1
call :run_suite "solstone-core-generate-wire" "lib" "" "" "" || exit /b 1
echo === cargo test --locked (optional native speech worker wire and process boundary) ===
call :run_suite "solstone-core-speech-wire" "lib" "" "" "" || exit /b 1
call :run_suite "solstone-core-speech-wire" "test" "speech_worker_process" "full-tests" "" || exit /b 1
echo === cargo test --locked (Windows portal installer Job ownership) ===
call :run_suite "solstone-core-convey-shell" "lib" "" "full-tests" "thinking_install" || exit /b 1
call :run_suite "solstone-core-convey-shell" "lib" "" "full-tests" "thinking_install::windows::tests::native::windows_installer_job_receipt --exact --ignored --nocapture" || exit /b 1
echo === cargo test --locked (confidential processing is offered on Windows) ===
call :run_exact_library "solstone-core-spp-ratls" "nvattest_authority::tests::only_a_platform_with_a_verifier_target_offers_confidential_processing" || exit /b 1
call :run_exact_library "solstone-core-spp-ratls" "nvattest_authority::tests::no_shipped_platform_holds_its_owners_back" || exit /b 1
call :run_exact_library "solstone-core-spp-ratls" "ratls::channel::tests::no_shipped_platform_is_refused_a_channel" || exit /b 1
call :run_exact_library "solstone-core-spp-attest" "nvgpu::windows::tests::child_environment_discards_ambient_configuration_case_insensitively" || exit /b 1
call :run_exact_library "solstone-core-spp-attest" "nvgpu::windows::tests::child_paths_refuse_network_paths_and_count_utf16_units" || exit /b 1
call :run_exact_integration "solstone-core-spp-attest" "windows_verifier" "signed_layout_refuses_missing_or_changed_executable_ca_and_runtime" "test-hooks" || exit /b 1
call :run_exact_integration "solstone-core-spp-attest" "windows_verifier" "production_spawn_clears_hostile_environment_and_uses_the_verified_directory" "test-hooks" || exit /b 1
call :run_exact_integration "solstone-core-spp-ratls" "attested_channels" "fixture_seam_refuses_every_non_loopback_endpoint_before_resolution" "full-tests,test-hooks" || exit /b 1
call :run_exact_integration "solstone-core-spp-ratls" "attested_channels" "certificate_evidence_nonce_spki_criticality_and_presence_are_enforced" "full-tests,test-hooks" || exit /b 1
call :run_exact_integration "solstone-core-spp-ratls" "attested_channels" "exporter_mismatch_rejects_after_a_verified_certificate" "full-tests,test-hooks" || exit /b 1
call :run_exact_integration "solstone-core-spp-ratls" "attested_channels" "exact_spprat1_preface_nonce_and_exporter_request_establish_channel" "full-tests,test-hooks" || exit /b 1
call :run_exact_integration "solstone-core-spp-ratls" "attested_channels" "certificate_rejection_allows_only_the_bodyless_proof_request_and_closes" "full-tests,test-hooks" || exit /b 1
call :run_exact_library "solstone-core-brain" "presentation::tests::a_platform_with_no_hardware_check_says_so_on_every_brain_surface" || exit /b 1
call :run_exact_library "solstone-core-thinking" "brain::tests::this_platform_offers_confidential_processing" || exit /b 1
call :run_exact_library "solstone-core-thinking" "brain::tests::with_no_hardware_check_confidential_processing_reads_not_on_platform" || exit /b 1
call :run_exact_library "solstone-core-convey-shell" "thinking::tests::no_hardware_check_refuses_confidential_turn_on" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-convey-shell" "thinking::tests::a_confidential_lane_turned_on_before_still_turns_off" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-check" "tests::windows_gpu_verdict_rows_and_linux_probe_failure" || exit /b 1
call :run_exact_library "solstone-core-local" "vulkan::tests::verdict_table_enforces_6_gib_device_local_minimum" || exit /b 1
call :run_exact_library "solstone-core-local" "install::fit_report::tests::windows_gpu_fit_verdicts" || exit /b 1
call :run_exact_library "solstone-core-local" "install::fit_report::tests::windows_gpu_fit_downgrades_ok_when_package_not_ready" || exit /b 1
call :run_exact_library "solstone-core-local" "install::tests::windows_admission_enforces_gpu_verdict_before_local_target" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-local" "install::tests::windows_admission_early_refusal_terminal_status" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-local" "install::tests::metal_runtime_requires_the_supported_platform_without_ready_state" || exit /b 1
call :run_exact_library "solstone-core-local" "install::tests::windows_admission_reaches_acquirer_at_floor" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-local" "install::tests::windows_admission_package_failure_is_a_new_terminal_attempt" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-setup" "steps::tests::windows_setup_readiness_enforces_6_gib_minimum" || exit /b 1
call :run_exact_library "solstone-core-thinking" "local::tests::bootstrap_status_projects_error_code_and_synthetic_interruption" || exit /b 1
call :run_exact_library "solstone-core-thinking" "local::tests::bootstrap_reports_a_failure_to_persist_the_refusal" || exit /b 1
call :run_exact_library "solstone-core-system" "provider_runtime::launch::tests::windows_is_vulkan_allocation_failure_matching" || exit /b 1
call :run_exact_library "solstone-core-system" "provider_runtime::launch::tests::windows_startup_collector_is_bounded_and_retires" || exit /b 1
call :run_exact_library "solstone-core-system" "provider_runtime::launch::tests::windows_host_reports_gpu_unavailable_for_empty_vulkan_or_package_unavailable" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-system" "provider_runtime::launch::tests::windows_launch_vulkan_admission_and_allocation" "full-tests" || exit /b 1
call :run_exact_integration "solstone-core-convey-shell" "thinking_runs_dom" "thinking_runs_dom_contract" || exit /b 1
call :run_exact_integration "solstone-core-convey-shell" "thinking_runs_dom" "thinking_failed_installs_dom_from_persisted_status" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core" "solstone-core" "install_provider::tests::local_unavailable_readiness_refuses_without_executor" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core" "solstone-core" "install_provider::tests::local_refusal_reports_persistence_failure" "full-tests" || exit /b 1
echo === cargo test --locked (Windows paired-device door listens on this computer by default) ===
call :run_suite "solstone-core-convey-shell" "lib" "" "full-tests" "local_network" || exit /b 1
call :run_suite "solstone-core-convey-shell" "lib" "" "full-tests" "windows_firewall" || exit /b 1
:: solstone-core legs build with the features every shipped journal carries
:: (core\distribution\shipped-core-features.txt), so they test what owners run
:: and share one dependency build with the agent-connector build below.
call :phase native-dispatch
echo === cargo test --locked (Windows brain owner dispatcher) ===
call :run_exact_integration "solstone-core-journal-bin" "windows_hosted_native_exit" "unhosted_journal_brain_owner_dispatches_to_native_binary" || exit /b 1
call :run_exact_library "solstone-core-brain-owner" "tests::full::owner_refresh_bundled_success_converges_to_ready" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-brain-owner" "tests::full::owner_refresh_bundled_prerequisite_failures_skip_generate_and_stay_non_ready" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-brain-owner" "tests::full::owner_refresh_generate_failure_records_unhealthy_or_blocked" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-brain-owner" "tests::full::owner_refresh_stale_expected_fingerprint_short_circuits" "full-tests" || exit /b 1

echo === cargo test --locked (Windows installer process identity) ===
cargo test --manifest-path core\Cargo.toml --locked -p solstone-core --bin solstone-core --features full-tests,journal-mcp-endpoint install_provider::tests::local_install_reaches_existing_lease_with_current_process_identity -- --exact --nocapture || exit /b 1

echo === cargo test --locked (portable journal config substrate) ===
call :run_suite "solstone-core-journal-config" "lib" "" "" "" || exit /b 1
echo === cargo test --locked (credential-bound publication and lease controls) ===
call :run_exact_library "solstone-core-journal-io" "whole_journal_restore::windows_tests::admitted_use_and_drain_share_the_canonical_windows_key" "full-tests" || exit /b 1
echo === cargo test --locked (a restore during setup on the recorded path) ===
call :run_exact_library "solstone-core-journal-io" "whole_journal_restore::windows_tests::publication_pauses_the_journal_and_only_its_own_attempt_clears_it" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "whole_journal_restore::windows_tests::publication_never_overwrites_and_adoption_retires_the_previous_attempt" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "whole_journal_restore::windows_tests::a_changed_or_unreadable_record_stays_paused_and_is_never_rewritten" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-backup-runtime" "restore::tests::init_sweep::a_setup_restore_runs_on_the_record_and_leaves_only_the_snapshot" || exit /b 1
call :run_exact_library "solstone-core-backup-runtime" "restore::tests::init_sweep::a_stopped_setup_restore_keeps_the_journal_paused_at_setup" || exit /b 1
call :run_exact_library "solstone-core-backup-runtime" "restore::tests::mobile_restore_publishes_before_copy_and_clears_after_postwork" || exit /b 1
call :run_exact_library "solstone-core-backup-web" "recovery_owner::tests::changed_retry_selection_is_refused_before_tools_or_drain" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "atomic::windows_tests::checked_bound_replace_windows_cancellation_keeps_original_and_normal_publication_works" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "atomic::windows_tests::checked_bound_replace_windows_root_replacement_receives_no_stage_or_destination" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "lease::bound_lease_tests::checked_bound_lease_contends_with_the_original_path_lease_and_releases" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "lease::bound_lease_tests::checked_bound_lease_revalidation_refuses_replacement_without_unlocking_the_original" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "lease::bound_lease_tests::checked_bound_lease_root_replacement_after_check_receives_no_lease" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "locking::any_holder_probe_tests::any_holder_probe_sees_shared_and_exclusive_holders_and_creates_nothing" || exit /b 1
call :run_exact_library "solstone-core-segment" "face_backfill::tests::live_users_share_the_model_and_backfill_yields_to_each_of_them" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-entity" "store::faceprints::tests::disk::bounded_trust_tries_honour_their_wait_and_tell_busy_from_failed" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-ingest" "photos::tests::a_new_photo_and_each_duplicate_answer_as_published" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-ingest" "photos::tests::refusals_answer_as_published_and_write_nothing" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-ingest" "photos::tests::a_switched_off_source_waits_without_running_the_receipt" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-ingest" "photos::tests::a_photo_waiting_on_the_holding_lock_is_answered_retryable" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-convey-shell" "photos_library::tests::a_photo_through_the_upload_lands_as_the_copy_route_lands_it" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-convey-shell" "photos_library::tests::refused_photos_through_the_upload_write_no_segment" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-config-write" "bound_commit::windows_tests::windows_publishes_unflushed_through_the_retained_parent_and_confirms_it" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-config-write" "bound_commit::windows_tests::windows_refuses_a_changed_fingerprint_without_writing" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-config-write" "bound_commit::credential_publication_tests::credential_transition_runs_once_under_both_existing_sidecars" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-config-write" "bound_commit::credential_publication_tests::refused_locked_transition_keeps_original_config_bytes" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-config-write" "bound_commit::credential_publication_tests::unrelated_mutation_has_no_credential_transition_or_brain_directory" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-brain" "writer::tests::first_rejection_publishes_its_binding_with_initially_absent_key" "full-tests" || exit /b 1

echo === cargo test --locked (confidential calls reach the supervisor over a private pipe) ===
call :run_exact_library "solstone-core-callosum" "private_pipe::tests::a_caller_with_the_secret_is_admitted_and_both_ends_talk" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-callosum" "private_pipe::tests::a_caller_without_the_secret_is_refused" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-callosum" "private_pipe::tests::a_pipe_no_one_serves_reads_as_absent" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-generate-wire" "broker::tests::a_handed_over_call_is_answered_by_the_supervisor_as_it_would_answer_directly" || exit /b 1
call :run_exact_library "solstone-core-generate-wire" "broker::tests::a_full_broker_reads_the_call_then_answers_busy" || exit /b 1

echo === cargo test --locked --no-run (solstone-core Windows library harness) ===
cargo test --manifest-path core\Cargo.toml --locked -p solstone-core --lib --features test-hooks,journal-mcp-endpoint --no-run || exit /b 1

call :run_exact_library "solstone-core" "supervisor::host::tests::program_folder_adopted_journal_refuses_boot_and_preserves_cleanup" "full-tests,test-hooks,journal-mcp-endpoint" || exit /b 1

echo === owner evidence exporter controls ===
powershell -NoProfile -File scripts\win-owner-evidence-tests.ps1 || exit /b 1

echo === cargo test --locked journal-io ordinary-owner inventory control ===
set "JOURNAL_WIN_CI_OWNER_RAIL=core\target\x86_64-pc-windows-msvc\debug\solstone-core-win-owner-rail.exe"
set "JOURNAL_WIN_CI_OWNER_LEASE=C:\ProgramData\solstone\journal-win-owner-rail\ordinary-owner.lease.json"
"%JOURNAL_WIN_CI_OWNER_RAIL%" recover-held --lease "%JOURNAL_WIN_CI_OWNER_LEASE%" || goto :ordinary_owner_failed
"%JOURNAL_WIN_CI_OWNER_RAIL%" prepare --lease "%JOURNAL_WIN_CI_OWNER_LEASE%" --worktree "%CD%" --worker "%CD%\%JOURNAL_WIN_CI_OWNER_RAIL%" --expected-commit "%EXPECTED_JOURNAL_COMMIT%" --expected-lock "%EXPECTED_JOURNAL_CARGO_LOCK_SHA256%" --vcvars "%VSINSTALL%\VC\Auxiliary\Build\vcvarsall.bat" --owner-account "%SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT%" --refs-root-env SOLSTONE_JOURNAL_WIN_REFS_ROOT || goto :ordinary_owner_failed
powershell -NoProfile -Command "$lease = Get-Content $env:JOURNAL_WIN_CI_OWNER_LEASE | ConvertFrom-Json; if ([string]::IsNullOrWhiteSpace($lease.nonce)) { exit 1 }; Set-Content -Encoding ascii -Path 'core\target\journal-win-ci-owner-nonce.cmd' -Value ('set JOURNAL_WIN_CI_PREPARED_OWNER_NONCE=' + $lease.nonce)" || goto :ordinary_owner_failed
call core\target\journal-win-ci-owner-nonce.cmd || goto :ordinary_owner_failed
del /q core\target\journal-win-ci-owner-nonce.cmd >nul 2>&1
if not defined JOURNAL_WIN_CI_PREPARED_OWNER_NONCE goto :ordinary_owner_failed
"%JOURNAL_WIN_CI_OWNER_RAIL%" launch --lease "%JOURNAL_WIN_CI_OWNER_LEASE%" || goto :ordinary_owner_cleanup_failed
set "JOURNAL_WIN_CI_ORDINARY_OWNER_LOG=core\target\journal-win-ci-ordinary-owner-%RANDOM%%RANDOM%.log"
"%JOURNAL_WIN_CI_OWNER_RAIL%" await --lease "%JOURNAL_WIN_CI_OWNER_LEASE%" > "%JOURNAL_WIN_CI_ORDINARY_OWNER_LOG%" 2>&1
set "JOURNAL_WIN_CI_ORDINARY_OWNER_STATUS=%ERRORLEVEL%"
type "%JOURNAL_WIN_CI_ORDINARY_OWNER_LOG%"
powershell -NoProfile -Command "$text = [IO.File]::ReadAllText($env:JOURNAL_WIN_CI_ORDINARY_OWNER_LOG); if ([regex]::Matches($text, '(?m)^JOURNAL_WIN_CI_ORDINARY_OWNER_CONTROL=passed\r?$').Count -eq 1) { exit 0 }; exit 1"
set "JOURNAL_WIN_CI_ORDINARY_OWNER_MARKER_STATUS=%ERRORLEVEL%"
powershell -NoProfile -Command "$text = [IO.File]::ReadAllText($env:JOURNAL_WIN_CI_ORDINARY_OWNER_LOG); if ([regex]::Matches($text, '(?m)^JOURNAL_WIN_CI_ORDINARY_OWNER_REFS=passed\r?$').Count -eq 1) { exit 0 }; exit 1"
set "JOURNAL_WIN_CI_ORDINARY_OWNER_REFS_STATUS=%ERRORLEVEL%"
if not "%JOURNAL_WIN_CI_ORDINARY_OWNER_STATUS%"=="0" (
  rem `cleanup` itself verifies TerminalVerified, so an unbound, timed-out, or
  rem scheduler-uncertain outcome remains held and this cannot delete it.
  "%JOURNAL_WIN_CI_OWNER_RAIL%" cleanup --lease "%JOURNAL_WIN_CI_OWNER_LEASE%" || goto :ordinary_owner_failed
  goto :ordinary_owner_failed
)
if not "%JOURNAL_WIN_CI_ORDINARY_OWNER_MARKER_STATUS%"=="0" goto :ordinary_owner_failed
if not "%JOURNAL_WIN_CI_ORDINARY_OWNER_REFS_STATUS%"=="0" goto :ordinary_owner_failed
powershell -NoProfile -File scripts\win-owner-evidence.ps1 -LeasePath "%JOURNAL_WIN_CI_OWNER_LEASE%" -OutputPath "core\target\journal-win-owner-evidence.json" -ExpectedNonce "%JOURNAL_WIN_CI_PREPARED_OWNER_NONCE%" -ExpectedCommit "%EXPECTED_JOURNAL_COMMIT%" -ExpectedLock "%EXPECTED_JOURNAL_CARGO_LOCK_SHA256%" -ExpectedOwnerAccount "%SOLSTONE_JOURNAL_WIN_OWNER_ACCOUNT%" || goto :ordinary_owner_failed
"%JOURNAL_WIN_CI_OWNER_RAIL%" cleanup --lease "%JOURNAL_WIN_CI_OWNER_LEASE%" || goto :ordinary_owner_failed
del /q "%JOURNAL_WIN_CI_ORDINARY_OWNER_LOG%" >nul 2>&1
set "JOURNAL_WIN_CI_ORDINARY_OWNER_EVIDENCE=passed"

echo === cargo test --locked (journal-io library) ===
call :run_suite "solstone-core-journal-io" "lib" "" "" "" || exit /b 1
echo === cargo test --locked (offload library with filesystem contracts) ===
call :run_suite "solstone-core-offload" "lib" "" "full-tests" "--test-threads=1" || exit /b 1
echo === abandoned offload stage and recorded restore recovery ===
call :run_exact_library "solstone-core-journal-io" "media::activity_carrier::tests::abandoned_stage_retirement_removes_only_empty_or_its_download" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-retention" "restore_intent::abandoned::windows_tests::unpublished_recorded_restore_releases_stage_and_intent_on_windows" "full-tests" || exit /b 1
echo === native backup page cleanup ownership ===
call :run_exact_library "solstone-core-backup-web" "cleanup::native_tests::backup_native_cleanup_ownership" "full-tests" "ignored" || exit /b 1
echo === checking required journal portability tests ===
call :require_journal_test tests::config_strip_matches_python_control_whitespace || exit /b 1
call :require_journal_test tests::ensure_journal_dir_reports_non_directory_parent || exit /b 1
echo === cargo test --locked (journal library) ===
call :run_suite "solstone-core-journal" "lib" "" "" "" || exit /b 1
echo === cargo test --locked (ingest resolve: the write path paired apps upload through) ===
call :run_suite "solstone-core-ingest-resolve" "lib" "" "" "" || exit /b 1
echo === cargo test --locked (import preview never inherits parent admission) ===
call :run_exact_library solstone-core-import-web preview::tests::a_preview_child_does_not_receive_its_parents_launch_admission full-tests || exit /b 1
echo === cargo test --locked (PDF import worker: signed-package resolution and argv) ===
call :run_suite "solstone-core-import-sources" "lib" "" "" "document::windows_worker" || exit /b 1
echo === cargo test --locked (imported files keep their source time: documents and images) ===
call :run_suite "solstone-core-import-sources" "lib" "" "" "shared::windows_set_times_tests" || exit /b 1
call :run_suite "solstone-core-import-sources" "lib" "" "" "image::tests::an_imported_image_keeps_its_bytes_and_source_time" || exit /b 1
call :run_suite "solstone-core-import-sources" "test" "source_document_contracts" "" "document::ac8_document_preserves_owner_source_and_installs_private_mtime_copy --exact" || exit /b 1
call :run_exact_integration "solstone-core-import-sources" "source_document_contracts" "document::attached_note_import_keeps_drawings_with_one_document_across_replay_and_collision" || exit /b 1
echo === cargo test --locked (raw email attachment landing, Sense reads, web serving, deletion/relocation) ===
call :run_exact_library "solstone-core-format" "content::segment_items::scope_e_tests::raw_attachment_names_extensions_kinds_and_content_classification" || exit /b 1
call :run_exact_library "solstone-core-format" "content::segment_items::scope_e_tests::pending_raw_attachments_partitions_exhaustively_and_ignores_symlinks" || exit /b 1
call :run_exact_library "solstone-core-format" "content::segment_items::scope_e_tests::raw_attachment_is_complete_guards_silent_loss_and_allows_concurrent_deletion" || exit /b 1
call :run_exact_library "solstone-core-format" "content::segment_items::scope_e_tests::derive_attachment_state_and_origin_handle_all_kinds_legacy_removal_promoted_secondary_and_phase1" || exit /b 1
call :run_exact_library "solstone-core-import-sources" "email_attachment::tests::email_attachment_success_all_four_kinds_enqueues_and_handles_originals" || exit /b 1
call :run_exact_library "solstone-core-import-sources" "email_attachment::tests::email_attachment_settled_refusals_unlink_when_not_kept_and_skip_reentry" || exit /b 1
call :run_exact_library "solstone-core-import-sources" "email_attachment::tests::email_attachment_unavailable_and_vision_refused_backoff_preserve_counts_and_settle_on_seventh" || exit /b 1
call :run_exact_library "solstone-core-import-sources" "email_attachment::tests::email_attachment_crash_recovery_concurrent_deletion_lock_contention_and_symlink" || exit /b 1
call :run_exact_library "solstone-core-email" "tests::document_attachments_land_raw_without_pdf_check_and_upgrade_cleanly_from_v1_policy" || exit /b 1
call :run_exact_library "solstone-core-email" "tests::scope_e_fetch_outcomes_manual_retry_shared_host_tombstone_and_phase1_upgrade" || exit /b 1
call :run_exact_library "solstone-core-email" "tests::scope_e_concurrent_choice_widen_queue_item_and_status_during_inflight_sync" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-transcripts-web" "serve_file::scope_e_tests::serve_file_rejects_raw_email_attachments_and_items_case_insensitively" || exit /b 1
call :run_exact_library "solstone-core-transcripts-web" "segment_item::tests::owner_reads_raw_att_original_and_rejects_symlink" || exit /b 1
call :run_exact_integration "solstone-core-import-host" "import_host" "email_deletions::partial_edit_deletes_unread_raw_attachment_with_one_unit_and_relocation_moves_unread_with_third_reply" || exit /b 1
call :run_exact_integration "solstone-core-import-host" "import_host" "email_deletions::publish_email_batch_excludes_raw_att_from_thinking_count_and_late_landing_skips_publish" || exit /b 1
call :run_exact_library "solstone-core-settings-web" "email::tests::scope_e_per_run_trash_relocates_unread_att_and_resync_requested_drains_cleanly" || exit /b 1

:: The agent connector: the journal binary with it compiled in, its audit
:: record, and both its routine and boundary suites. The boundary suite is
:: what proves no tool call is served before its admission record exists.
call :phase shipped-core
echo === cargo build --locked (journal with the agent connector) ===
cargo build --manifest-path core\Cargo.toml --locked -p solstone-core --bin solstone-core --features journal-mcp-endpoint || exit /b 1
echo === cargo test --locked (agent connector audit record) ===
call :run_suite "solstone-core-mcp-audit" "lib" "" "" "" || exit /b 1
echo === cargo test --locked (agent connector routine suite) ===
call :run_suite "solstone-core-mcp-endpoint" "lib" "" "" "--test-threads=1" || exit /b 1
call :run_suite "solstone-core-home" "lib" "" "" "weekly" || exit /b 1
call :run_suite "solstone-core-convey-shell" "test" "source_link" "" "--test-threads=1" || exit /b 1
call :run_exact_integration "solstone-core-convey-shell" "source_link" "weekly_reflection_source_links" || exit /b 1
call :run_exact_library "solstone-core-mcp-endpoint" "tools::week::tests::whole_journal_grant_advertises_and_calls_get_week" || exit /b 1
call :run_exact_library "solstone-core-mcp-endpoint" "tools::week::tests::memory_and_quote_leave_outs_are_independent" || exit /b 1
call :run_exact_library "solstone-core-mcp-endpoint" "tools::week::tests::navigation_read_failures_refuse_but_malformed_candidates_are_skipped" || exit /b 1
call :run_exact_library "solstone-core-callosum" "reader::tests::reported_zone_accepts_relative_journal_paths" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-callosum" "reader::tests::reported_zone_only_reads_bounded_regular_receipts" "full-tests" || exit /b 1
echo === cargo test --locked (agent connector boundary suite) ===
call :run_suite "solstone-core-mcp-endpoint" "lib" "" "full-tests,test-hooks" "--test-threads=1" || exit /b 1
call :run_suite "solstone-core-segment" "lib" "" "full-tests" "agent_memory_ --test-threads=1" || exit /b 1
call :run_suite "solstone-core-journal-io" "lib" "" "full-tests" "relative_tests --test-threads=1" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "locking::existing_read_lock_tests::existing_read_lock_creates_nothing_and_excludes_the_authority_writer" "full-tests,test-hooks" || exit /b 1
call :run_exact_library "solstone-core-retention" "door::tests::segment_delete_waits_for_ordinary_and_nested_readers" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-retention" "door::tests::segment_delete_refuses_a_claim_that_appears_during_retry" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-retention" "door::tests::segment_delete_refuses_a_reader_that_outlives_the_retry_budget" "full-tests" || exit /b 1
cargo clippy --manifest-path core\Cargo.toml --locked -p solstone-core-retention -p solstone-core-memory-original --all-targets --no-deps --features full-tests,test-hooks -- -D warnings || exit /b 1
echo JOURNAL_WIN_CI_MCP_ENDPOINT=executed/pass
echo === cargo test --locked (journal doctor library, platform checks included) ===
:: Every other leg compiles the doctor only as a dependency.
call :run_suite "solstone-core-doctor" "lib" "" "full-tests" "" || exit /b 1

call :run_exact_library "solstone-core-system" "process::platform::launch_control::installed_task_controls::installed_entry_refuses_cross_variant_and_every_changed_action_field" || exit /b 1
call :run_exact_library "solstone-core-system" "process::platform::launch_control::installed_task_controls::installed_wire_refuses_hosted_fields_unknown_variant_and_file_grants" || exit /b 1
call :run_exact_library "solstone-core-system" "process::platform::launch_control::installed_task_controls::guard_extraction_refuses_every_partial_set_and_non_unicode_value" || exit /b 1
call :run_exact_library "solstone-core-journal-cli" "runner::installed_task_controls::installed_request_preserves_exact_public_action" || exit /b 1
call :run_exact_library "solstone-core-journal-cli" "runner::installed_task_controls::installed_request_refuses_partial_non_unicode_and_rewritten_action" || exit /b 1
call :run_exact_library "solstone-core-journal-cli" "runner::installed_task_controls::installed_forwarding_refuses_changed_argv_before_launch" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "writer_admission::tests::full_process_tests::unavailable_memory_retains_cache_until_source_can_be_checked" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "db::derived_recovery_tests::failed_membership_repair_rolls_back_classification_and_cursor" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "db::derived_recovery_tests::missing_memberships_invalidates_only_classification_and_preserves_search" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "classification_batch::tests::classification_batch_missing_facet_memberships_restarts_without_losing_search" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "chunk_sources::tests::apply_path_lookup_rollback_on_failure" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-indexer-query" "execute_tests::repaired_memberships_deny_partial_rows_then_restore_only_authorized_results" "" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "writer_admission::tests::full_process_tests::two_writers_exclude_each_other_before_source_and_cursor_reads" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "writer_admission::tests::full_process_tests::process_death_releases_the_lease_and_reacquire_keeps_the_sidecar" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "writer_admission::tests::full_process_tests::memory_rescan_paused_before_database_creation_makes_prune_wait" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "writer_admission::tests::full_process_tests::classification_batch_releases_admission_before_the_post_commit_barrier" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "writer_admission::tests::full_process_tests::completed_prune_rejects_a_later_rescan_of_the_removed_original" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "writer_admission::tests::full_process_tests::all_mutators_wait_for_admission_while_readers_remain_available" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-indexer-store" "writer_admission::tests::full_process_tests::classification_drain_stops_on_a_busy_next_batch" "full-tests" || exit /b 1
call :run_exact_binary "solstone-core" "solstone-core" "tests::indexer_classifications" "full-tests,journal-mcp-endpoint" || exit /b 1
call :run_exact_binary "solstone-core" "solstone-core" "tests::indexer_path_lookup" "full-tests,journal-mcp-endpoint" || exit /b 1
call :run_exact_library "solstone-core-journal-cli" "local_ops::tests::facet_doctor_merge_queues_under_a_held_writer_and_releases_trust" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-service-unit" "windows_action::tests::guarded_action_round_trips_nondefault_port_and_unicode_path" || exit /b 1
call :run_exact_library "solstone-core-service-unit" "windows_action::tests::rejects_missing_partial_duplicate_malformed_and_extra_guard_fields" || exit /b 1
call :run_exact_library "solstone-core-service-unit" "windows_action::tests::quoting_matches_independent_literal_vectors" || exit /b 1
call :run_exact_library "solstone-core-service-unit" "windows_task_readback::tests::accepts_scheduler_metadata_without_weakening_action_validation" || exit /b 1
call :run_exact_library "solstone-core-service-unit" "windows_task_readback::tests::utf16_saved_artifact_retains_complete_action" || exit /b 1
call :run_exact_library "solstone-core-service-unit" "windows_task_readback::tests::requires_unified_engine_and_exact_exec_identity" || exit /b 1
call :run_exact_library "solstone-core-service-unit" "windows_task_readback::tests::refuses_duplicate_actions_triggers_wrong_namespace_and_privilege" || exit /b 1

call :phase registry
echo === running native Windows suite gate from registry ===
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-registry-tests.ps1 || exit /b 1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-registry.ps1 || exit /b 1

if not exist core\target\journal-win-ci-evidence-vars.cmd exit /b 1
call core\target\journal-win-ci-evidence-vars.cmd || exit /b 1
del /q core\target\journal-win-ci-evidence-vars.cmd >nul 2>&1

:: Detect another operator replacing the persistent checkout while Cargo ran.
:: The driver-side lock normally serializes this rail; this second check keeps
:: an out-of-band checkout from earning a source-bound success marker.
call :verify_source_binding || exit /b 1

echo JOURNAL_WIN_CI_HEAD=%JOURNAL_WIN_CI_HEAD%
echo JOURNAL_WIN_CI_CARGO_LOCK_SHA256=%JOURNAL_WIN_CI_CARGO_LOCK_SHA256%
echo JOURNAL_WIN_CI_BACKUP_EVIDENCE=%JOURNAL_WIN_CI_BACKUP_EVIDENCE%
echo JOURNAL_WIN_CI_CLOUD_SYNC_EVIDENCE=%JOURNAL_WIN_CI_CLOUD_SYNC_EVIDENCE%
echo JOURNAL_WIN_CI_ORDINARY_OWNER_EVIDENCE=%JOURNAL_WIN_CI_ORDINARY_OWNER_EVIDENCE%
call :phase gate-end
echo === JOURNAL_WIN_CI_OK: source-bound native Windows MSVC journal gate passed; launch preparation, Job ownership, and mandatory NTFS and ReFS receipt markers were emitted and validated from their child logs ===
exit /b 0

:ordinary_owner_failed
set "JOURNAL_WIN_CI_ORDINARY_OWNER_EVIDENCE=failed"
echo ERROR: ordinary-owner inventory control did not both exit successfully and emit JOURNAL_WIN_CI_ORDINARY_OWNER_CONTROL=passed
exit /b 1

:ordinary_owner_cleanup_failed
goto :ordinary_owner_failed

:run_suite
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-batch.ps1 -Mode run -IndexPath "%JOURNAL_WIN_CI_BATCH_INDEX%" -Package "%~1" -Kind "%~2" -Target "%~3" -Features "%~4" -SuiteArgs "%~5"
exit /b %ERRORLEVEL%

:require_journal_test
set "JOURNAL_WIN_CI_TEST=%~1"
set "JOURNAL_WIN_CI_TEST_LOG=core\target\journal-win-ci-required-%RANDOM%%RANDOM%.log"
if not defined JOURNAL_WIN_CI_BATCH_INDEX goto :require_journal_test_cargo
if not exist "%JOURNAL_WIN_CI_BATCH_INDEX%" goto :require_journal_test_cargo
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-batch.ps1 -Mode run -IndexPath "%JOURNAL_WIN_CI_BATCH_INDEX%" -Package "solstone-core-journal" -Kind "lib" -ExactTest "%JOURNAL_WIN_CI_TEST%" -LogPath "%JOURNAL_WIN_CI_TEST_LOG%"
set "JOURNAL_WIN_CI_TEST_EXIT=%ERRORLEVEL%"
if "%JOURNAL_WIN_CI_TEST_EXIT%"=="86" goto :require_journal_test_cargo
goto :require_journal_test_check
:require_journal_test_cargo
cargo test --manifest-path core\Cargo.toml --locked -p solstone-core-journal --lib -- --exact "%JOURNAL_WIN_CI_TEST%" --show-output > "%JOURNAL_WIN_CI_TEST_LOG%" 2>&1
set "JOURNAL_WIN_CI_TEST_EXIT=%ERRORLEVEL%"
:require_journal_test_check
type "%JOURNAL_WIN_CI_TEST_LOG%"
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\check-win-exact-result.ps1 -LogPath "%JOURNAL_WIN_CI_TEST_LOG%" -TestName "%JOURNAL_WIN_CI_TEST%" -TestExitCode %JOURNAL_WIN_CI_TEST_EXIT% || exit /b 1
exit /b 0

:phase
echo JOURNAL_WIN_CI_PHASE name=%~1 clock=%TIME%
exit /b 0

:run_exact_library
set "JOURNAL_WIN_CI_EXACT_LOG=core\target\journal-win-ci-library-%RANDOM%%RANDOM%.log"
set "JOURNAL_WIN_CI_EXACT_FEATURES="
if not "%~3"=="" set "JOURNAL_WIN_CI_EXACT_FEATURES=--features %~3"
set "JOURNAL_WIN_CI_EXACT_IGNORED="
set "JOURNAL_WIN_CI_BATCH_IGNORED="
if "%~4"=="ignored" set "JOURNAL_WIN_CI_EXACT_IGNORED=--ignored"
if "%~4"=="ignored" set "JOURNAL_WIN_CI_BATCH_IGNORED=-Ignored"
if not defined JOURNAL_WIN_CI_BATCH_INDEX goto :run_exact_library_cargo
if not exist "%JOURNAL_WIN_CI_BATCH_INDEX%" goto :run_exact_library_cargo
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-batch.ps1 -Mode run -IndexPath "%JOURNAL_WIN_CI_BATCH_INDEX%" -Package "%~1" -Kind "lib" -Features "%~3" -ExactTest "%~2" %JOURNAL_WIN_CI_BATCH_IGNORED% -LogPath "%JOURNAL_WIN_CI_EXACT_LOG%"
set "JOURNAL_WIN_CI_EXACT_EXIT=%ERRORLEVEL%"
if "%JOURNAL_WIN_CI_EXACT_EXIT%"=="86" goto :run_exact_library_cargo
goto :run_exact_library_check
:run_exact_library_cargo
cargo test --manifest-path core\Cargo.toml --locked -p "%~1" --lib %JOURNAL_WIN_CI_EXACT_FEATURES% -- --exact "%~2" %JOURNAL_WIN_CI_EXACT_IGNORED% --show-output > "%JOURNAL_WIN_CI_EXACT_LOG%" 2>&1
set "JOURNAL_WIN_CI_EXACT_EXIT=%ERRORLEVEL%"
:run_exact_library_check
type "%JOURNAL_WIN_CI_EXACT_LOG%"
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\check-win-exact-result.ps1 -LogPath "%JOURNAL_WIN_CI_EXACT_LOG%" -TestName "%~2" -TestExitCode %JOURNAL_WIN_CI_EXACT_EXIT% || exit /b 1
exit /b 0


:run_exact_integration
set "JOURNAL_WIN_CI_EXACT_LOG=core\target\journal-win-ci-integration-%RANDOM%%RANDOM%.log"
set "JOURNAL_WIN_CI_EXACT_FEATURES="
if not "%~4"=="" set "JOURNAL_WIN_CI_EXACT_FEATURES=--features %~4"
if not defined JOURNAL_WIN_CI_BATCH_INDEX goto :run_exact_integration_cargo
if not exist "%JOURNAL_WIN_CI_BATCH_INDEX%" goto :run_exact_integration_cargo
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-batch.ps1 -Mode run -IndexPath "%JOURNAL_WIN_CI_BATCH_INDEX%" -Package "%~1" -Kind "test" -Target "%~2" -Features "%~4" -ExactTest "%~3" -LogPath "%JOURNAL_WIN_CI_EXACT_LOG%"
set "JOURNAL_WIN_CI_EXACT_EXIT=%ERRORLEVEL%"
if "%JOURNAL_WIN_CI_EXACT_EXIT%"=="86" goto :run_exact_integration_cargo
goto :run_exact_integration_check
:run_exact_integration_cargo
cargo test --manifest-path core\Cargo.toml --locked -p "%~1" --test "%~2" %JOURNAL_WIN_CI_EXACT_FEATURES% -- --exact "%~3" --show-output > "%JOURNAL_WIN_CI_EXACT_LOG%" 2>&1
set "JOURNAL_WIN_CI_EXACT_EXIT=%ERRORLEVEL%"
:run_exact_integration_check
type "%JOURNAL_WIN_CI_EXACT_LOG%"
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\check-win-exact-result.ps1 -LogPath "%JOURNAL_WIN_CI_EXACT_LOG%" -TestName "%~3" -TestExitCode %JOURNAL_WIN_CI_EXACT_EXIT% || exit /b 1
exit /b 0


:run_exact_binary
set "JOURNAL_WIN_CI_EXACT_LOG=core\target\journal-win-ci-binary-%RANDOM%%RANDOM%.log"
if not defined JOURNAL_WIN_CI_BATCH_INDEX goto :run_exact_binary_cargo
if not exist "%JOURNAL_WIN_CI_BATCH_INDEX%" goto :run_exact_binary_cargo
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-batch.ps1 -Mode run -IndexPath "%JOURNAL_WIN_CI_BATCH_INDEX%" -Package "%~1" -Kind "bin" -Target "%~2" -Features "%~4" -ExactTest "%~3" -LogPath "%JOURNAL_WIN_CI_EXACT_LOG%"
set "JOURNAL_WIN_CI_EXACT_EXIT=%ERRORLEVEL%"
if "%JOURNAL_WIN_CI_EXACT_EXIT%"=="86" goto :run_exact_binary_cargo
goto :run_exact_binary_check
:run_exact_binary_cargo
cargo test --manifest-path core\Cargo.toml --locked -p "%~1" --bin "%~2" --features "%~4" -- --exact "%~3" --show-output > "%JOURNAL_WIN_CI_EXACT_LOG%" 2>&1
set "JOURNAL_WIN_CI_EXACT_EXIT=%ERRORLEVEL%"
:run_exact_binary_check
type "%JOURNAL_WIN_CI_EXACT_LOG%"
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\check-win-exact-result.ps1 -LogPath "%JOURNAL_WIN_CI_EXACT_LOG%" -TestName "%~3" -TestExitCode %JOURNAL_WIN_CI_EXACT_EXIT% || exit /b 1
exit /b 0

:verify_source_binding
git rev-parse HEAD >nul 2>&1 || ( echo ERROR: git rev-parse HEAD failed; restore the transferred checkout and retry & exit /b 1 )
set "JOURNAL_WIN_CI_HEAD="
for /f "usebackq tokens=*" %%i in (`git rev-parse HEAD`) do set "JOURNAL_WIN_CI_HEAD=%%i"
if not defined JOURNAL_WIN_CI_HEAD ( echo ERROR: git rev-parse HEAD returned no commit; restore the transferred checkout and retry & exit /b 1 )
if not "%JOURNAL_WIN_CI_HEAD%"=="%EXPECTED_JOURNAL_COMMIT%" ( echo ERROR: transferred HEAD does not match EXPECTED_JOURNAL_COMMIT; restore the transferred bundle and retry & exit /b 1 )

git status --porcelain=v1 --untracked-files=all --ignore-submodules=none >nul 2>&1 || ( echo ERROR: git status failed; restore the transferred checkout and retry & exit /b 1 )
set "JOURNAL_WIN_CI_DIRTY="
for /f "usebackq delims=" %%i in (`git status --porcelain=v1 --untracked-files=all --ignore-submodules=none`) do set "JOURNAL_WIN_CI_DIRTY=1"
if defined JOURNAL_WIN_CI_DIRTY ( echo ERROR: transferred checkout is dirty; restore the exact clean bundle and retry & exit /b 1 )

set "JOURNAL_WIN_CI_CARGO_LOCK_SHA256="
for /f "usebackq tokens=*" %%i in (`powershell -NoProfile -Command "(Get-FileHash -LiteralPath 'core/Cargo.lock' -Algorithm SHA256).Hash.ToLowerInvariant()"`) do set "JOURNAL_WIN_CI_CARGO_LOCK_SHA256=%%i"
if not defined JOURNAL_WIN_CI_CARGO_LOCK_SHA256 ( echo ERROR: core/Cargo.lock SHA-256 could not be computed; restore the tracked lockfile and retry & exit /b 1 )
if not "%JOURNAL_WIN_CI_CARGO_LOCK_SHA256%"=="%EXPECTED_JOURNAL_CARGO_LOCK_SHA256%" ( echo ERROR: core/Cargo.lock SHA-256 does not match the transferred binding; restore the exact lockfile and retry & exit /b 1 )
exit /b 0

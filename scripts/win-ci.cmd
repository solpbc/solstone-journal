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

if not exist core\target mkdir core\target
if not exist "%SystemDrive%\var\tmp" mkdir "%SystemDrive%\var\tmp" || ( echo ERROR: could not create %SystemDrive%\var\tmp & exit /b 1 )

:: Acquire the complete lockfile before compilation, rather than discovering
:: a missing dependency late in a native suite on a fresh build host.
call :phase fetch
echo === cargo fetch --locked (complete dependency graph) ===
cargo fetch --manifest-path core\Cargo.toml --locked || exit /b 1
cargo metadata --manifest-path core\Cargo.toml --locked --offline --all-features --filter-platform x86_64-pc-windows-msvc --format-version 1 >nul || exit /b 1

call :phase distribution
echo === cargo build --locked (distribution recorder for the FFmpeg toolchain bootstrap) ===
cargo build --manifest-path core\Cargo.toml --locked -p solstone-core-distribution --bin solstone-distribution || exit /b 1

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

:: Build the portable substrate and CI runner, then run Windows clippy across
:: --workspace --all-targets before test prebuild so Windows-only lint fails fast.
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
call :run_exact_integration "solstone-core-import-sources" "source_archive_contracts" "archive_merge::portable_export_and_merge_preserve_colliding_owner_names" || exit /b 1

call :phase portable
echo === cargo test --locked (retention architecture contract) ===
call :run_suite "solstone-core-retention" "test" "architecture" "" "" || exit /b 1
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
echo === cargo test --locked (Windows local thinking runtime and generate wire) ===
rem solstone-core-vulkan-probe built in the unified substrate cargo build above.
call :run_suite "solstone-core-vulkan-probe" "bin" "solstone-core-vulkan-probe" "" "" || exit /b 1
call :run_suite "solstone-core-generate-wire" "lib" "" "" "" || exit /b 1
echo === cargo test --locked (Windows portal installer Job ownership receipt) ===
call :run_exact_library "solstone-core-convey-shell" "thinking_install::windows::tests::native::windows_installer_job_receipt" "full-tests" "ignored" || exit /b 1
echo === cargo test --locked (confidential processing attested channels) ===
call :run_exact_integration "solstone-core-spp-ratls" "attested_channels" "fixture_seam_refuses_every_non_loopback_endpoint_before_resolution" "full-tests,test-hooks" || exit /b 1
call :run_exact_integration "solstone-core-spp-ratls" "attested_channels" "certificate_evidence_nonce_spki_criticality_and_presence_are_enforced" "full-tests,test-hooks" || exit /b 1
call :run_exact_integration "solstone-core-spp-ratls" "attested_channels" "exporter_mismatch_rejects_after_a_verified_certificate" "full-tests,test-hooks" || exit /b 1
call :run_exact_integration "solstone-core-spp-ratls" "attested_channels" "exact_spprat1_preface_nonce_and_exporter_request_establish_channel" "full-tests,test-hooks" || exit /b 1
call :run_exact_integration "solstone-core-spp-ratls" "attested_channels" "certificate_rejection_allows_only_the_bodyless_proof_request_and_closes" "full-tests,test-hooks" || exit /b 1
echo === cargo test --locked (Thinking DOM contract and persisted install states) ===
call :run_suite "solstone-core-convey-shell" "test" "thinking_runs_dom" "full-tests" "" || exit /b 1

echo === cargo test --locked (solstone-core binary tests) ===
call :run_exact_binary "solstone-core" "solstone-core" "install_provider::tests::local_unavailable_readiness_refuses_without_executor" "full-tests,journal-mcp-endpoint" || exit /b 1
call :run_exact_binary "solstone-core" "solstone-core" "install_provider::tests::local_refusal_reports_persistence_failure" "full-tests,journal-mcp-endpoint" || exit /b 1
call :run_exact_binary "solstone-core" "solstone-core" "install_provider::tests::local_install_reaches_existing_lease_with_current_process_identity" "full-tests,journal-mcp-endpoint" || exit /b 1
call :run_exact_binary "solstone-core" "solstone-core" "tests::indexer_classifications" "full-tests,journal-mcp-endpoint" || exit /b 1
call :run_exact_binary "solstone-core" "solstone-core" "tests::indexer_path_lookup" "full-tests,journal-mcp-endpoint" || exit /b 1

echo === cargo test --locked --no-run (solstone-core Windows library harness) ===
cargo test --manifest-path core\Cargo.toml --locked -p solstone-core --lib --features test-hooks,journal-mcp-endpoint --no-run || exit /b 1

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

echo === cargo test --locked (journal-io library and Windows bound/lease controls) ===
call :run_suite "solstone-core-journal-io" "lib" "" "" "" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "whole_journal_restore::windows_tests::admitted_use_and_drain_share_the_canonical_windows_key" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "whole_journal_restore::windows_tests::publication_pauses_the_journal_and_only_its_own_attempt_clears_it" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "whole_journal_restore::windows_tests::publication_never_overwrites_and_adoption_retires_the_previous_attempt" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "whole_journal_restore::windows_tests::a_changed_or_unreadable_record_stays_paused_and_is_never_rewritten" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "atomic::windows_tests::checked_bound_replace_windows_cancellation_keeps_original_and_normal_publication_works" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "atomic::windows_tests::checked_bound_replace_windows_root_replacement_receives_no_stage_or_destination" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "lease::bound_lease_tests::checked_bound_lease_contends_with_the_original_path_lease_and_releases" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "lease::bound_lease_tests::checked_bound_lease_revalidation_refuses_replacement_without_unlocking_the_original" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "lease::bound_lease_tests::checked_bound_lease_root_replacement_after_check_receives_no_lease" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "media::activity_carrier::tests::abandoned_stage_retirement_removes_only_empty_or_its_download" "full-tests" || exit /b 1
call :run_suite "solstone-core-journal-io" "lib" "" "full-tests" "relative_tests --test-threads=1" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "windows_sync_dir::windows_reparse_tests::checked_listing_returns_surviving_unselected_junction_as_other" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "windows_sync_dir::windows_reparse_tests::checked_listing_refuses_unselected_junction_disappearance" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "windows_sync_dir::windows_reparse_tests::checked_listing_refuses_unselected_junction_replaced_by_regular_file" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "windows_sync_dir::windows_reparse_tests::checked_listing_refuses_unselected_regular_file_replaced_by_junction" "full-tests" || exit /b 1
call :run_exact_library "solstone-core-journal-io" "locking::existing_read_lock_tests::existing_read_lock_creates_nothing_and_excludes_the_authority_writer" "full-tests,test-hooks" || exit /b 1

echo === native backup page cleanup ownership ===
call :run_exact_library "solstone-core-backup-web" "cleanup::native_tests::backup_native_cleanup_ownership" "full-tests" "ignored" || exit /b 1

echo === cargo test --locked (imported documents and email deletion contracts) ===
call :run_exact_integration "solstone-core-import-sources" "source_document_contracts" "document::ac8_document_preserves_owner_source_and_installs_private_mtime_copy" || exit /b 1
call :run_exact_integration "solstone-core-import-sources" "source_document_contracts" "document::attached_note_import_keeps_drawings_with_one_document_across_replay_and_collision" || exit /b 1
call :run_exact_integration "solstone-core-import-host" "import_host" "email_deletions::partial_edit_deletes_unread_raw_attachment_with_one_unit_and_relocation_moves_unread_with_third_reply" || exit /b 1
call :run_exact_integration "solstone-core-import-host" "import_host" "email_deletions::publish_email_batch_excludes_raw_att_from_thinking_count_and_late_landing_skips_publish" || exit /b 1

:: The agent connector default-feature routine suite runs here because its
:: not(feature = "full-tests") population is excluded by the featured registry run.
echo === cargo test --locked (agent connector routine suite) ===
call :run_suite "solstone-core-mcp-endpoint" "lib" "" "" "--test-threads=1" || exit /b 1

call :phase fixtures
echo === staging immutable prebuilt fixture binaries for Windows registry ===
set "JOURNAL_WIN_CI_FIXTURES_ENV=core\target\journal-win-ci-fixtures-env-%RANDOM%%RANDOM%.cmd"
del /q "%JOURNAL_WIN_CI_FIXTURES_ENV%" >nul 2>&1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-stage-fixtures.ps1 -RepositoryRoot "%CD%" -StageDir "%CD%\core\target\journal-win-ci-fixtures" -EnvScriptPath "%CD%\%JOURNAL_WIN_CI_FIXTURES_ENV%" || ( echo ERROR: staging prebuilt fixture binaries failed & exit /b 1 )
if not exist "%JOURNAL_WIN_CI_FIXTURES_ENV%" ( echo ERROR: staged fixture env script was not created & exit /b 1 )
call "%JOURNAL_WIN_CI_FIXTURES_ENV%" || ( echo ERROR: staged fixture env script failed & exit /b 1 )
del /q "%JOURNAL_WIN_CI_FIXTURES_ENV%" >nul 2>&1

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
if not defined JOURNAL_WIN_CI_BATCH_INDEX goto :run_suite_cargo
if not exist "%JOURNAL_WIN_CI_BATCH_INDEX%" goto :run_suite_cargo
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-batch.ps1 -Mode run -IndexPath "%JOURNAL_WIN_CI_BATCH_INDEX%" -Package "%~1" -Kind "%~2" -Target "%~3" -Features "%~4" -SuiteArgs "%~5"
set "JOURNAL_WIN_CI_SUITE_EXIT=%ERRORLEVEL%"
if "%JOURNAL_WIN_CI_SUITE_EXIT%"=="86" goto :run_suite_cargo
exit /b %JOURNAL_WIN_CI_SUITE_EXIT%
:run_suite_cargo
set "JOURNAL_WIN_CI_SUITE_FEATURES="
if not "%~4"=="" set "JOURNAL_WIN_CI_SUITE_FEATURES=--features %~4"
set "JOURNAL_WIN_CI_SUITE_EXTRA="
if not "%~5"=="" set "JOURNAL_WIN_CI_SUITE_EXTRA=-- %~5"
if /i "%~2"=="lib" (
  cargo test --manifest-path core\Cargo.toml --locked -p "%~1" --lib %JOURNAL_WIN_CI_SUITE_FEATURES% %JOURNAL_WIN_CI_SUITE_EXTRA%
  exit /b %ERRORLEVEL%
)
if /i "%~2"=="bin" (
  if "%~3"=="" ( echo ERROR: run_suite bin requires target name & exit /b 1 )
  cargo test --manifest-path core\Cargo.toml --locked -p "%~1" --bin "%~3" %JOURNAL_WIN_CI_SUITE_FEATURES% %JOURNAL_WIN_CI_SUITE_EXTRA%
  exit /b %ERRORLEVEL%
)
if /i "%~2"=="test" (
  if "%~3"=="" ( echo ERROR: run_suite test requires target name & exit /b 1 )
  cargo test --manifest-path core\Cargo.toml --locked -p "%~1" --test "%~3" %JOURNAL_WIN_CI_SUITE_FEATURES% %JOURNAL_WIN_CI_SUITE_EXTRA%
  exit /b %ERRORLEVEL%
)
echo ERROR: run_suite unsupported target kind "%~2"
exit /b 1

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
if not defined JOURNAL_WIN_CI_HEAD ( echo ERROR: git rev-parse HEAD returned no commit & exit /b 1 )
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

@echo off
:: SPDX-License-Identifier: AGPL-3.0-only
:: Copyright (c) 2026 sol pbc
::
:: Targeted native Windows landing runner for selected workspace crates.
:: Verifies exact source binding at start and end, computes the Windows test
:: plan via solstone-ci, stages FFmpeg tools only when needed, runs Windows
:: clippy and tests, and emits JOURNAL_WIN_CI_LANDING_OK (never JOURNAL_WIN_CI_OK).
:: Keep this runner CRLF-materialized: cmd.exe label calls fail on LF-only rewrites.
setlocal enableextensions
cd /d "%~dp0.." || exit /b 1

set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
set "CARGO_INCREMENTAL=0"
set "CARGO_PROFILE_DEV_DEBUG=0"
set "CARGO_BUILD_TARGET=x86_64-pc-windows-msvc"
set "CARGO_ENCODED_RUSTFLAGS=-Ctarget-feature=+crt-static"
set "RUSTFLAGS="

if not defined EXPECTED_JOURNAL_COMMIT ( echo ERROR: EXPECTED_JOURNAL_COMMIT is required; rerun through win-host-ci-landing & exit /b 1 )
if not defined EXPECTED_JOURNAL_CARGO_LOCK_SHA256 ( echo ERROR: EXPECTED_JOURNAL_CARGO_LOCK_SHA256 is required; rerun through win-host-ci-landing & exit /b 1 )
if not defined JOURNAL_WIN_CI_PACKAGES ( echo ERROR: JOURNAL_WIN_CI_PACKAGES is required; rerun through win-host-ci-landing & exit /b 1 )
powershell -NoProfile -Command "if ($env:EXPECTED_JOURNAL_COMMIT -notmatch '^[0-9a-f]{40}$' -or $env:EXPECTED_JOURNAL_CARGO_LOCK_SHA256 -notmatch '^[0-9a-f]{64}$') { exit 1 }" || ( echo ERROR: source-binding values must be lowercase full commit and SHA-256 hex & exit /b 1 )
powershell -NoProfile -Command "if ($env:JOURNAL_WIN_CI_PACKAGES -notmatch '^[a-z0-9][a-z0-9_-]*(,[a-z0-9][a-z0-9_-]*)*$') { exit 1 }" || ( echo ERROR: JOURNAL_WIN_CI_PACKAGES contains invalid characters & exit /b 1 )
if defined JOURNAL_WIN_CI_TEST_FILTER (
  powershell -NoProfile -Command "if ($env:JOURNAL_WIN_CI_TEST_FILTER -notmatch '^[A-Za-z0-9_.:/-]+$') { exit 1 }" || ( echo ERROR: JOURNAL_WIN_CI_TEST_FILTER contains invalid characters & exit /b 1 )
)

call :verify_source_binding || exit /b 1

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" ( echo ERROR: vswhere not found at "%VSWHERE%" & exit /b 1 )
set "VSINSTALL="
for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "VSINSTALL=%%i"
if not defined VSINSTALL ( echo ERROR: VS Build Tools with VC.Tools.x86.x64 not found & exit /b 1 )
call "%VSINSTALL%\VC\Auxiliary\Build\vcvarsall.bat" x64 >nul || ( echo ERROR: vcvarsall failed & exit /b 1 )

echo === cargo fetch --locked (Windows landing) ===
cargo fetch --manifest-path core\Cargo.toml --locked || exit /b 1

echo === cargo build --locked (solstone-ci landing planner) ===
cargo build --manifest-path core\Cargo.toml --locked --offline -p solstone-core-repository-contracts --bin solstone-ci || exit /b 1

if not exist core\target mkdir core\target
if not exist "%SystemDrive%\var\tmp" mkdir "%SystemDrive%\var\tmp" || ( echo ERROR: could not create %SystemDrive%\var\tmp & exit /b 1 )
set "JOURNAL_WIN_CI_LANDING_PLAN=core\target\win-ci-landing-plan.json"
set "JOURNAL_WIN_CI_LANDING_RESULT=core\target\win-ci-landing-result.json"
del /q "%JOURNAL_WIN_CI_LANDING_PLAN%" "%JOURNAL_WIN_CI_LANDING_RESULT%" >nul 2>&1

echo === solstone-ci windows-landing-plan ===
core\target\x86_64-pc-windows-msvc\debug\solstone-ci.exe windows-landing-plan --packages "%JOURNAL_WIN_CI_PACKAGES%" > "%JOURNAL_WIN_CI_LANDING_PLAN%" || ( echo ERROR: solstone-ci windows-landing-plan failed & exit /b 1 )

set "JOURNAL_WIN_CI_NEEDS_FFMPEG="
for /f "usebackq tokens=*" %%i in (`powershell -NoProfile -Command "$p = Get-Content -Raw -LiteralPath $env:JOURNAL_WIN_CI_LANDING_PLAN | ConvertFrom-Json; if ($p.needs_ffmpeg) { '1' } else { '0' }"`) do set "JOURNAL_WIN_CI_NEEDS_FFMPEG=%%i"
if not "%JOURNAL_WIN_CI_NEEDS_FFMPEG%"=="0" if not "%JOURNAL_WIN_CI_NEEDS_FFMPEG%"=="1" (
  echo ERROR: could not determine FFmpeg requirement from landing plan
  exit /b 1
)

if "%JOURNAL_WIN_CI_NEEDS_FFMPEG%"=="0" goto :skip_ffmpeg
echo === cargo build --locked (distribution recorder for FFmpeg toolchain bootstrap) ===
cargo build --manifest-path core\Cargo.toml --locked --offline -p solstone-core-distribution --bin solstone-distribution || exit /b 1
if not defined JOURNAL_WIN_CI_FFMPEG_TOOLS_ROOT set "JOURNAL_WIN_CI_FFMPEG_TOOLS_ROOT=%USERPROFILE%\sj-ffmpeg-tools"
if not defined JOURNAL_WIN_CI_FFMPEG_INPUT_ROOT set "JOURNAL_WIN_CI_FFMPEG_INPUT_ROOT=%JOURNAL_WIN_CI_FFMPEG_TOOLS_ROOT%\inputs"
set "JOURNAL_WIN_CI_FFMPEG_ENV=core\target\journal-win-ci-landing-ffmpeg-env-%RANDOM%%RANDOM%.cmd"
echo === acquiring the pinned FFmpeg build toolchain ===
core\target\x86_64-pc-windows-msvc\debug\solstone-distribution.exe acquire ffmpeg-windows-tools --dest "%JOURNAL_WIN_CI_FFMPEG_INPUT_ROOT%" || ( echo ERROR: pinned FFmpeg build toolchain acquisition failed & exit /b 1 )
echo === staging the pinned FFmpeg build toolchain ===
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-ffmpeg-tools.ps1 -Mode stage -RepositoryRoot "%CD%" -ToolsRoot "%JOURNAL_WIN_CI_FFMPEG_TOOLS_ROOT%" -InputRoot "%JOURNAL_WIN_CI_FFMPEG_INPUT_ROOT%" -Recorder "%CD%\core\target\x86_64-pc-windows-msvc\debug\solstone-distribution.exe" -EnvironmentScript "%CD%\%JOURNAL_WIN_CI_FFMPEG_ENV%" || ( echo ERROR: pinned FFmpeg build toolchain staging failed & exit /b 1 )
call "%JOURNAL_WIN_CI_FFMPEG_ENV%" || ( echo ERROR: staged FFmpeg build toolchain environment could not be applied & exit /b 1 )
del /q "%JOURNAL_WIN_CI_FFMPEG_ENV%" >nul 2>&1
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-ffmpeg-tools.ps1 -Mode assert -RepositoryRoot "%CD%" -ToolsRoot "%JOURNAL_WIN_CI_FFMPEG_TOOLS_ROOT%" || ( echo ERROR: staged FFmpeg build toolchain did not verify & exit /b 1 )
goto :after_ffmpeg
:skip_ffmpeg
echo === skipping FFmpeg toolchain staging (not needed by selected packages) ===
:after_ffmpeg

powershell -NoProfile -ExecutionPolicy Bypass -File scripts\win-ci-landing.ps1 -PlanPath "%JOURNAL_WIN_CI_LANDING_PLAN%" -ResultPath "%JOURNAL_WIN_CI_LANDING_RESULT%" -TestFilter "%JOURNAL_WIN_CI_TEST_FILTER%" || exit /b 1

set "JOURNAL_WIN_CI_LANDING_CANONICAL_PACKAGES="
set "JOURNAL_WIN_CI_LANDING_TESTS_PASSED="
for /f "usebackq tokens=*" %%i in (`powershell -NoProfile -Command "$r = Get-Content -Raw -LiteralPath $env:JOURNAL_WIN_CI_LANDING_RESULT | ConvertFrom-Json; $r.packages"`) do set "JOURNAL_WIN_CI_LANDING_CANONICAL_PACKAGES=%%i"
for /f "usebackq tokens=*" %%i in (`powershell -NoProfile -Command "$r = Get-Content -Raw -LiteralPath $env:JOURNAL_WIN_CI_LANDING_RESULT | ConvertFrom-Json; $r.tests_passed"`) do set "JOURNAL_WIN_CI_LANDING_TESTS_PASSED=%%i"
if not defined JOURNAL_WIN_CI_LANDING_CANONICAL_PACKAGES ( echo ERROR: landing result missing packages & exit /b 1 )
if not defined JOURNAL_WIN_CI_LANDING_TESTS_PASSED ( echo ERROR: landing result missing tests_passed & exit /b 1 )

call :verify_source_binding || exit /b 1

echo JOURNAL_WIN_CI_HEAD=%JOURNAL_WIN_CI_HEAD%
echo JOURNAL_WIN_CI_CARGO_LOCK_SHA256=%JOURNAL_WIN_CI_CARGO_LOCK_SHA256%
echo JOURNAL_WIN_CI_LANDING_PACKAGES=%JOURNAL_WIN_CI_LANDING_CANONICAL_PACKAGES%
echo JOURNAL_WIN_CI_LANDING_TESTS_PASSED=%JOURNAL_WIN_CI_LANDING_TESTS_PASSED%
if defined JOURNAL_WIN_CI_TEST_FILTER echo JOURNAL_WIN_CI_TEST_FILTER=%JOURNAL_WIN_CI_TEST_FILTER%
echo === JOURNAL_WIN_CI_LANDING_OK: source-bound Windows landing passed ===
exit /b 0

:verify_source_binding
git rev-parse HEAD >nul 2>&1 || ( echo ERROR: git rev-parse HEAD failed & exit /b 1 )
set "JOURNAL_WIN_CI_HEAD="
for /f "usebackq tokens=*" %%i in (`git rev-parse HEAD`) do set "JOURNAL_WIN_CI_HEAD=%%i"
if not defined JOURNAL_WIN_CI_HEAD ( echo ERROR: git rev-parse HEAD returned no commit & exit /b 1 )
if not "%JOURNAL_WIN_CI_HEAD%"=="%EXPECTED_JOURNAL_COMMIT%" ( echo ERROR: transferred HEAD does not match EXPECTED_JOURNAL_COMMIT & exit /b 1 )

git status --porcelain=v1 --untracked-files=all --ignore-submodules=none >nul 2>&1 || ( echo ERROR: git status failed & exit /b 1 )
set "JOURNAL_WIN_CI_DIRTY="
for /f "usebackq delims=" %%i in (`git status --porcelain=v1 --untracked-files=all --ignore-submodules=none`) do set "JOURNAL_WIN_CI_DIRTY=1"
if defined JOURNAL_WIN_CI_DIRTY ( echo ERROR: transferred checkout is dirty & exit /b 1 )

set "JOURNAL_WIN_CI_CARGO_LOCK_SHA256="
for /f "usebackq tokens=*" %%i in (`powershell -NoProfile -Command "(Get-FileHash -LiteralPath 'core/Cargo.lock' -Algorithm SHA256).Hash.ToLowerInvariant()"`) do set "JOURNAL_WIN_CI_CARGO_LOCK_SHA256=%%i"
if not defined JOURNAL_WIN_CI_CARGO_LOCK_SHA256 ( echo ERROR: core/Cargo.lock SHA-256 could not be computed & exit /b 1 )
if not "%JOURNAL_WIN_CI_CARGO_LOCK_SHA256%"=="%EXPECTED_JOURNAL_CARGO_LOCK_SHA256%" ( echo ERROR: core/Cargo.lock SHA-256 does not match the transferred binding & exit /b 1 )
exit /b 0

# solstone Makefile
# Rust-native AI-driven desktop journaling toolkit

# Keep temporary paths in their physical spelling. macOS exposes /var as a
# symlink to /private/var; mixing the two spellings makes safety checks treat
# run-owned fixtures as symlink traversal and makes path assertions disagree
# about identical files.
# A full-gate entry may bring its own private tmpfs directory from the runner.
export TMPDIR := $(if $(SOLSTONE_CI_ENTRY_TMPDIR),$(SOLSTONE_CI_ENTRY_TMPDIR),$(shell cd /var/tmp && /bin/pwd -P))

.PHONY: install preflight uninstall test test-cov test-integration test-performance test-app test-only format format-check ci ci-full ci-full-windows clean clean-install coverage watch versions update pre-commit skills check-journal-device-sim check-distribution-route-protocol check-install-fast check-rust-fmt check-rust-msrv check-rust-clippy check-rust-clippy-full check-rust-unit check-rust-test check-rust-journal-mcp-endpoint check-rust-embedded-speech check-rust-classified-full-clippy-onnx check-rust-describe-cli-stubs check-rust-race check-rust-ios check-rust-macos check-rust-windows check-rust-deny check-rust-shipped-binaries build build-shipped-features build-sandbox-processing dev-package screen-ocr-rust-notices check-screen-ocr-rust-notices check-rust-sandbox-processing-build check-spl-dependency-pin audit contract check-contract build-native-sol-inventory check-native-sol-inventory check-native-sol-architecture dev all sandbox sandbox-stop install-models parakeet-helper parakeet-helper-clean check-rust-vad-analyze-test check-rust-onnx-stage check-rust-onnx-test check-rust-pdf-stage check-rust-pdf-test verify service-logs check-call-http-only check-tools-http-only require-win-remote-host sync-win-host win-host-ci win-host-ci-landing brand-sync FORCE

# Default target: build the native workspace.
all: build

# Virtual environment directory
VENV := .venv
VENV_BIN := $(VENV)/bin
VENV_PY := $(VENV_BIN)/python
PYTHON := $(VENV_PY)
RUST_MANIFEST := core/Cargo.toml
GIT ?= git
SCP ?= scp
SSH ?= ssh
WIN_REMOTE_HOST ?=

# Native binaries for the dev and sandbox targets. The wheel used to install
# these into the venv; the distribution tree ships them, and a development
# tree builds them. Run `make build` first if a target here reports one
# missing.
RUST_BIN := core/target/debug
RUST_TARGET_DIR := $(if $(strip $(CARGO_TARGET_DIR)),$(abspath $(CARGO_TARGET_DIR)),$(CURDIR)/core/target)
# Tests find the payload by walking up from their own binary, so from a target
# directory outside this checkout every test that needs it fails, and the run
# reads like a code failure. The test gates refuse that before building
# anything; other targets still build into any configured directory. A cloud
# ci-full builds on its own runner, so the local directory does not matter.
RUST_TEST_GATES := ci check-rust-unit test verify $(if $(strip $(SOLSTONE_CI_CLOUD)),,ci-full)
ifneq ($(strip $(filter $(RUST_TEST_GATES),$(MAKECMDGOALS))),)
RUST_TARGET_OUTSIDE_CHECKOUT := $(shell target='$(RUST_TARGET_DIR)'; while [ ! -e "$$target" ]; do target=$$(dirname "$$target"); done; target=$$(cd "$$target" && pwd -P); checkout=$$(cd '$(CURDIR)' && pwd -P); case "$$target/" in ("$$checkout/"*) ;; (*) echo outside ;; esac)
ifneq ($(RUST_TARGET_OUTSIDE_CHECKOUT),)
$(error Cargo target directory $(RUST_TARGET_DIR) is outside this checkout $(CURDIR) (symlinks followed). Tests find the payload by walking up from their own binary, so from there every test that needs it fails with "could not locate packaged talent roots". Unset CARGO_TARGET_DIR or point it inside this checkout, then rerun)
endif
endif
CI_CARGO_HOME := $(if $(strip $(CARGO_HOME)),$(abspath $(CARGO_HOME)),$(HOME)/.cargo)
CI_RUSTUP_HOME := $(if $(strip $(RUSTUP_HOME)),$(abspath $(RUSTUP_HOME)),$(HOME)/.rustup)
# CI is evidence collection, not an interactive debugger session. Pin these
# settings at the public and internal entry points so direct shells, recursive
# Make, and hostile caller assignments cannot silently recreate incremental or
# workspace debuginfo output. The built-in dev profile name stays unchanged,
# preserving the existing debug/ paths and cross-step reuse.
CI_CARGO_ENV_TARGETS := ci ci-contained ci-under-poison ci-prep-ffmpeg ci-full ci-full-under-poison ci-full-plan ci-full-prep ci-full-prep-cargo ci-full-prep-onnx ci-full-prep-pdf \
	\
	check-rust-classified-full-clippy-onnx \
	check-rust-journal-mcp-endpoint \
	check-rust-embedded-speech
ifneq ($(strip $(filter $(CI_CARGO_ENV_TARGETS),$(MAKECMDGOALS))),)
export CARGO_INCREMENTAL CARGO_PROFILE_DEV_DEBUG
endif
$(CI_CARGO_ENV_TARGETS): override CARGO_INCREMENTAL := 0
$(CI_CARGO_ENV_TARGETS): override CARGO_PROFILE_DEV_DEBUG := 0
FFMPEG_SOURCE_ARCHIVE := $(CURDIR)/target/ffmpeg-source-cache/ffmpeg.tar.gz
ONNX_RUNTIME_ARCHIVE_DIR := $(CURDIR)/target/speakers-analyze-runtime-cache
SERVICE_LEGACY_EVIDENCE_ROOT ?= core/fixtures/service_legacy_evidence
IOS_TARGET := aarch64-apple-ios
WINDOWS_TARGET := x86_64-pc-windows-msvc
RUST_HOST_EXCLUDES := --exclude solstone-core-speakers-analyze --exclude solstone-core-speakers-onnx --exclude solstone-core-vad-analyze
# Routine library/binary execution excludes only packages whose host-native
# linkage cannot enter the default workspace code-gate selection. A package
# keeps tests that spawn processes, open sockets, read host state or wait on the
# wall clock behind its non-default full-tests feature; its registry suite in
# core/ci/suites.toml enables that feature so ci-full runs them.
RUST_ROUTINE_EXCLUDES := $(RUST_HOST_EXCLUDES)
RUST_NATIVE_ROUTINE_PACKAGES := -p solstone-core-speakers-analyze -p solstone-core-speakers-onnx -p solstone-core-vad-analyze

# Every crate RUST_HOST_EXCLUDES removes from the workspace test selection is
# named here, and check-rust-onnx-test runs it. They are excluded because they
# link the pinned host ONNX Runtime, which a plain workspace `cargo test`
# cannot resolve. check-rust-test therefore excludes exactly those host-native
# packages from its workspace command, then calls the classified feature
# targets so both routine and broader same-crate evidence stay explicit.
# ci_gate_purity::every_host_excluded_crate_is_tested_by_a_ci_target keeps the
# two lists in step: adding a fourth --exclude without adding it here reds.
ONNX_HOST_TEST_PACKAGES := $(RUST_NATIVE_ROUTINE_PACKAGES)

# Only supervisor tests whose positive waits classify load-dilated exhaustion as
# explicit inconclusive outcomes belong here. The two supervisor-domain raw-poll
# tests (supervisor_boot and supervisor_providers), the session race
# (generate_session), and the two non-race tests
# (convey_restart_no_python_spawn and convey_process) remain out of scope because
# load could make their hard assertions report a false FAILED.
RUST_RACE_TEST_TARGETS := --test supervisor_app_stack --test supervisor_shutdown --test supervisor_tick
RUST_RACE_RUNS ?= 5
RUST_RACE_LOAD_JOBS ?= 12

REQUIRE_CARGO := command -v cargo >/dev/null 2>&1 || { echo "cargo is required for Rust checks; install cargo and retry" >&2; exit 1; }
REQUIRE_RUSTUP := command -v rustup >/dev/null 2>&1 || { echo "rustup is required for platform gates; install rustup and retry" >&2; exit 1; }

# Standalone from-source build-readiness check. Deliberately not a dependency
# of build/dev/test/ci/ci-full/install -- it changes nothing about any other
# target, it only reports. A dependency-free shell script.
preflight:
	@bash scripts/preflight_env.sh
# Prep measured, rather than merely anticipated, that a host GNU cargo build of
# solstone-core-speakers-analyze reaches GLIBC_2.34. These zig-GNU maturin args
# are therefore the checked-in developer path for the helper's GLIBC_2.27 floor.
SPEAKERS_ANALYZE_LINUX_X86_64_MATURIN_ARGS := --locked --zig --compatibility manylinux_2_27 --auditwheel skip --target x86_64-unknown-linux-gnu
SPEAKERS_ANALYZE_LINUX_AARCH64_MATURIN_ARGS := --locked --zig --compatibility manylinux_2_27 --auditwheel skip --target aarch64-unknown-linux-gnu
# The VAD helper bundles the SAME pinned CPU ONNX Runtime as the speakers
# helper (identical `ort` pin, identical onnxruntime 1.25.0 bytes), so it shares
# the GLIBC_2.27 floor and the same zig-GNU cross args.
VAD_ANALYZE_LINUX_X86_64_MATURIN_ARGS := --locked --zig --compatibility manylinux_2_27 --auditwheel skip --target x86_64-unknown-linux-gnu
VAD_ANALYZE_LINUX_AARCH64_MATURIN_ARGS := --locked --zig --compatibility manylinux_2_27 --auditwheel skip --target aarch64-unknown-linux-gnu
PDF_LINUX_X86_64_MATURIN_ARGS := --locked --zig --compatibility manylinux_2_27 --auditwheel skip --target x86_64-unknown-linux-gnu
PDF_LINUX_AARCH64_MATURIN_ARGS := --locked --zig --compatibility manylinux_2_27 --auditwheel skip --target aarch64-unknown-linux-gnu
# Host link inputs for the ONNX-bundling helpers. There is exactly ONE staged
# runtime directory per target — solstone-distribution acquire onnx owns the
# pinned URL/digest table — and the VAD targets reuse it rather than
# provisioning a second copy. Only the wheel *payload* is per-package, because
# each helper's build.rs rpath points at its own $ORIGIN/../lib/<package>.
# These inputs define what the native integrity gate measures. Protect the
# shell, physical repository root, host probes, and pinned mapping from Make's
# command-line variable precedence so a caller cannot redirect or narrow the
# gate while still receiving a successful result.
override SHELL := /bin/sh
override .SHELLFLAGS := -c
override REPO_ROOT := $(shell /bin/pwd -P)
override HOST_SYSTEM := $(shell /usr/bin/uname -s)
override HOST_ARCH := $(shell /usr/bin/uname -m)
override ONNX_RUNTIME_LINUX_X86_64_TARGET := linux-x86_64
override ONNX_RUNTIME_LINUX_X86_64_LINK_NAMES := libonnxruntime.so.1.25.0 libonnxruntime.so.1 libonnxruntime.so
override ONNX_RUNTIME_LINUX_X86_64_DIGEST := 6976c9c6b2db120e835a7091e2f4bd2308a76d3856a7181beb7e7a9b1e08f9e5
override ONNX_RUNTIME_LINUX_AARCH64_TARGET := linux-aarch64
override ONNX_RUNTIME_LINUX_AARCH64_LINK_NAMES := libonnxruntime.so.1.25.0 libonnxruntime.so.1 libonnxruntime.so
override ONNX_RUNTIME_LINUX_AARCH64_DIGEST := d47425026b2474e1deb0b8cf22f74cd943539af85873aa3fb8052862445beef3
override ONNX_RUNTIME_MACOS_ARM64_TARGET := macos-arm64
override ONNX_RUNTIME_MACOS_ARM64_LINK_NAMES := libonnxruntime.1.25.0.dylib libonnxruntime.dylib
override ONNX_RUNTIME_MACOS_ARM64_DIGEST := bafe7d3f3fa8e31195501e5694e73ef240708d5df039feb272b8d506d2783a74
override ONNX_RUNTIME_HOST_TARGET :=
override ONNX_RUNTIME_HOST_LINK_NAMES :=
override ONNX_RUNTIME_HOST_DIGEST :=
override ONNX_RUNTIME_HOST_HASH_PROGRAM :=
override ONNX_RUNTIME_HOST_HASH_ARGS :=
override ONNX_RUNTIME_HOST_LOADER_ENV :=
override SCREEN_OCR_HELPER_HOST_TRIPLE :=

ifeq ($(HOST_SYSTEM),Linux)
ifneq ($(filter x86_64 amd64,$(HOST_ARCH)),)
override ONNX_RUNTIME_HOST_TARGET := $(ONNX_RUNTIME_LINUX_X86_64_TARGET)
override ONNX_RUNTIME_HOST_DIGEST := $(ONNX_RUNTIME_LINUX_X86_64_DIGEST)
override ONNX_RUNTIME_HOST_LINK_NAMES := $(ONNX_RUNTIME_LINUX_X86_64_LINK_NAMES)
else ifneq ($(filter aarch64 arm64,$(HOST_ARCH)),)
override ONNX_RUNTIME_HOST_TARGET := $(ONNX_RUNTIME_LINUX_AARCH64_TARGET)
override ONNX_RUNTIME_HOST_DIGEST := $(ONNX_RUNTIME_LINUX_AARCH64_DIGEST)
override ONNX_RUNTIME_HOST_LINK_NAMES := $(ONNX_RUNTIME_LINUX_AARCH64_LINK_NAMES)
endif
override ONNX_RUNTIME_HOST_HASH_PROGRAM := /usr/bin/sha256sum
override ONNX_RUNTIME_HOST_LOADER_ENV := LD_LIBRARY_PATH
else ifeq ($(HOST_SYSTEM),Darwin)
ifneq ($(filter arm64 aarch64,$(HOST_ARCH)),)
override ONNX_RUNTIME_HOST_TARGET := $(ONNX_RUNTIME_MACOS_ARM64_TARGET)
override ONNX_RUNTIME_HOST_DIGEST := $(ONNX_RUNTIME_MACOS_ARM64_DIGEST)
override ONNX_RUNTIME_HOST_LINK_NAMES := $(ONNX_RUNTIME_MACOS_ARM64_LINK_NAMES)
override ONNX_RUNTIME_HOST_HASH_PROGRAM := /usr/bin/shasum
override ONNX_RUNTIME_HOST_HASH_ARGS := -a 256
override ONNX_RUNTIME_HOST_LOADER_ENV := DYLD_LIBRARY_PATH
endif
endif

ifeq ($(ONNX_RUNTIME_HOST_TARGET),linux-x86_64)
override SCREEN_OCR_HELPER_HOST_TRIPLE := x86_64-unknown-linux-gnu
else ifeq ($(ONNX_RUNTIME_HOST_TARGET),linux-aarch64)
override SCREEN_OCR_HELPER_HOST_TRIPLE := aarch64-unknown-linux-gnu
else ifeq ($(ONNX_RUNTIME_HOST_TARGET),macos-arm64)
override SCREEN_OCR_HELPER_HOST_TRIPLE := aarch64-apple-darwin
endif
override SCREEN_OCR_HELPER_BUILD_DIR := $(RUST_TARGET_DIR)/$(SCREEN_OCR_HELPER_HOST_TRIPLE)/release

override ONNX_RUNTIME_HOST_LINK_DIR := $(REPO_ROOT)/target/speakers-analyze-runtime-link/$(ONNX_RUNTIME_HOST_TARGET)
override ONNX_RUNTIME_HASH_PROBE_TEXT := solstone checksum verifier probe
override ONNX_RUNTIME_HASH_PROBE_DIGEST := 1629c6bcea388b9f721343d214f545f712c0bc70ed9f34866a08b0f8ccb2edb7

ifeq ($(ONNX_RUNTIME_HOST_LOADER_ENV),DYLD_LIBRARY_PATH)
# macOS system binaries strip DYLD_* from their inherited environment under
# SIP. Preserve an explicit Make value (`make DYLD_LIBRARY_PATH=...`) instead
# of pretending a value stripped before the recipe shell is still observable.
override VAD_ANALYZE_HOST_ORT_ENV := ORT_PREFER_DYNAMIC_LINK=true ORT_LIB_PATH="$(ONNX_RUNTIME_HOST_LINK_DIR)" DYLD_LIBRARY_PATH="$(ONNX_RUNTIME_HOST_LINK_DIR)$(if $(DYLD_LIBRARY_PATH),:$(DYLD_LIBRARY_PATH))"
else
override VAD_ANALYZE_HOST_ORT_ENV := ORT_PREFER_DYNAMIC_LINK=true ORT_LIB_PATH="$(ONNX_RUNTIME_HOST_LINK_DIR)" LD_LIBRARY_PATH="$(ONNX_RUNTIME_HOST_LINK_DIR)$${LD_LIBRARY_PATH:+:$$LD_LIBRARY_PATH}"
endif

REQUIRE_SUPPORTED_ONNX_HOST = test -n "$(ONNX_RUNTIME_HOST_TARGET)" || { echo "unsupported host for the pinned ONNX Runtime: observed $(HOST_SYSTEM)/$(HOST_ARCH); supported: Linux/x86_64, Linux/aarch64, Darwin/arm64" >&2; exit 1; }

# Define a shell function that first proves the selected digest instrument on
# fixed known input, then judges every link name from the pinned target table.
# Return 20 when the instrument is broken and 10 when staged data is invalid;
# callers can therefore prescribe a repair that can actually fix the failure.
define DEFINE_ONNX_RUNTIME_VALIDATOR
validate_onnx_runtime() { \
	runtime_dir="$$1"; \
	repair_command="$$2"; \
	require_regular_file="$$3"; \
	validation_error=''; \
	if [ ! -x "$(ONNX_RUNTIME_HOST_HASH_PROGRAM)" ]; then \
		validation_error="ONNX Runtime checksum verifier is unavailable: $(ONNX_RUNTIME_HOST_HASH_PROGRAM); install or repair that verifier and retry"; \
		return 20; \
	fi; \
	probe_file=$$(mktemp "$${TMPDIR:-/var/tmp}/solstone-onnx-hash-probe-XXXXXX") || { validation_error='could not create checksum verifier probe file'; return 20; }; \
	printf '%s\n' '$(ONNX_RUNTIME_HASH_PROBE_TEXT)' > "$$probe_file"; \
	if probe_output=$$("$(ONNX_RUNTIME_HOST_HASH_PROGRAM)" $(ONNX_RUNTIME_HOST_HASH_ARGS) "$$probe_file" 2>&1); then probe_status=0; else probe_status=$$?; fi; \
	rm -f "$$probe_file"; \
	probe_digest=$${probe_output%%[[:space:]]*}; \
	if [ "$$probe_status" -ne 0 ] || [ "$$probe_digest" != "$(ONNX_RUNTIME_HASH_PROBE_DIGEST)" ]; then \
		validation_error="ONNX Runtime checksum verifier failed its known-input check: $(ONNX_RUNTIME_HOST_HASH_PROGRAM) $(ONNX_RUNTIME_HOST_HASH_ARGS); install or repair that verifier and retry"; \
		return 20; \
	fi; \
	for library in $(ONNX_RUNTIME_HOST_LINK_NAMES); do \
		library_path="$$runtime_dir/$$library"; \
		if [ ! -f "$$library_path" ] || [ ! -r "$$library_path" ]; then \
			validation_error="invalid pinned host ONNX Runtime file: $$library_path (expected sha256 $(ONNX_RUNTIME_HOST_DIGEST), actual missing, non-file, or unreadable); run '$$repair_command' and retry"; \
			return 10; \
		fi; \
		if [ "$$require_regular_file" = true ] && [ -L "$$library_path" ]; then \
			validation_error="invalid pinned host ONNX Runtime file: $$library_path (expected sha256 $(ONNX_RUNTIME_HOST_DIGEST), actual symbolic link; regular file required); run '$$repair_command' and retry"; \
			return 10; \
		fi; \
		if digest_output=$$("$(ONNX_RUNTIME_HOST_HASH_PROGRAM)" $(ONNX_RUNTIME_HOST_HASH_ARGS) "$$library_path" 2>&1); then digest_status=0; else digest_status=$$?; fi; \
		actual_digest=$${digest_output%%[[:space:]]*}; \
		if [ "$$digest_status" -ne 0 ] || [ -z "$$actual_digest" ]; then \
			validation_error="could not checksum pinned host ONNX Runtime file: $$library_path (expected sha256 $(ONNX_RUNTIME_HOST_DIGEST), actual checksum input failure); run '$$repair_command' and retry"; \
			return 10; \
		fi; \
		if [ "$$actual_digest" != "$(ONNX_RUNTIME_HOST_DIGEST)" ]; then \
			validation_error="invalid pinned host ONNX Runtime file: $$library_path (expected sha256 $(ONNX_RUNTIME_HOST_DIGEST), actual $$actual_digest); run '$$repair_command' and retry"; \
			return 10; \
		fi; \
	done; \
	return 0; \
}
endef

REQUIRE_ONNX_HOST_RUNTIME = $(DEFINE_ONNX_RUNTIME_VALIDATOR); if validate_onnx_runtime "$(ONNX_RUNTIME_HOST_LINK_DIR)" "make check-rust-onnx-stage" false; then :; else validation_status=$$?; echo "$$validation_error" >&2; exit "$$validation_status"; fi
REQUIRE_SANDBOX_PROCESSING_PAYLOAD = $(DEFINE_ONNX_RUNTIME_VALIDATOR); if validate_onnx_runtime "$(RUST_TARGET_DIR)/lib/solstone-core-speakers-analyze" "make build-sandbox-processing" true; then :; else validation_status=$$?; echo "$$validation_error" >&2; exit "$$validation_status"; fi
override PDF_RUNTIME_HOST_TARGET :=
override PDF_RUNTIME_HOST_LIBRARY :=
override PDF_RUNTIME_HOST_DIGEST :=
override PDF_RUNTIME_LINUX_X86_64_DIGEST := 687dce861f959c7097d47c5864509d51a926a71b38322596a8ee3e7a99c6b96e
override PDF_RUNTIME_LINUX_AARCH64_DIGEST := 933f3d620cc8b58fb30a7f12a1bce8bf276da65caf39ff8fb2d04bc1268d53a3
override PDF_RUNTIME_MACOS_ARM64_DIGEST := df568fcd17a6a6296956aa79abea1181db187458432f360b084fec1cea7cd4d9
ifeq ($(HOST_SYSTEM),Linux)
ifneq ($(filter x86_64 amd64,$(HOST_ARCH)),)
override PDF_RUNTIME_HOST_TARGET := linux-x86_64
override PDF_RUNTIME_HOST_LIBRARY := libpdfium.so
override PDF_RUNTIME_HOST_DIGEST := $(PDF_RUNTIME_LINUX_X86_64_DIGEST)
else ifneq ($(filter aarch64 arm64,$(HOST_ARCH)),)
override PDF_RUNTIME_HOST_TARGET := linux-aarch64
override PDF_RUNTIME_HOST_LIBRARY := libpdfium.so
override PDF_RUNTIME_HOST_DIGEST := $(PDF_RUNTIME_LINUX_AARCH64_DIGEST)
endif
else ifeq ($(HOST_SYSTEM),Darwin)
ifneq ($(filter arm64 aarch64,$(HOST_ARCH)),)
override PDF_RUNTIME_HOST_TARGET := macos-arm64
override PDF_RUNTIME_HOST_LIBRARY := libpdfium.dylib
override PDF_RUNTIME_HOST_DIGEST := $(PDF_RUNTIME_MACOS_ARM64_DIGEST)
endif
endif
override PDF_RUNTIME_HOST_LINK_DIR := $(REPO_ROOT)/target/pdfium-runtime-link/$(PDF_RUNTIME_HOST_TARGET)
REQUIRE_SUPPORTED_PDF_HOST = test -n "$(PDF_RUNTIME_HOST_TARGET)" || { echo "unsupported host for the pinned PDFium runtime: observed $(HOST_SYSTEM)/$(HOST_ARCH); supported: Linux/x86_64, Linux/aarch64, Darwin/arm64" >&2; exit 1; }

define DEFINE_PDF_RUNTIME_VALIDATOR
validate_pdf_runtime() { \
	validation_error=''; \
	if [ ! -x "$(ONNX_RUNTIME_HOST_HASH_PROGRAM)" ]; then \
		validation_error="PDFium checksum verifier is unavailable: $(ONNX_RUNTIME_HOST_HASH_PROGRAM); install or repair that verifier and retry"; \
		return 20; \
	fi; \
	probe_file=$$(mktemp "$${TMPDIR:-/var/tmp}/solstone-pdfium-hash-probe-XXXXXX") || { validation_error='could not create checksum verifier probe file'; return 20; }; \
	printf '%s\n' '$(ONNX_RUNTIME_HASH_PROBE_TEXT)' > "$$probe_file"; \
	if probe_output=$$("$(ONNX_RUNTIME_HOST_HASH_PROGRAM)" $(ONNX_RUNTIME_HOST_HASH_ARGS) "$$probe_file" 2>&1); then probe_status=0; else probe_status=$$?; fi; \
	rm -f "$$probe_file"; \
	probe_digest=$${probe_output%%[[:space:]]*}; \
	if [ "$$probe_status" -ne 0 ] || [ "$$probe_digest" != "$(ONNX_RUNTIME_HASH_PROBE_DIGEST)" ]; then \
		validation_error="PDFium checksum verifier failed its known-input check: $(ONNX_RUNTIME_HOST_HASH_PROGRAM) $(ONNX_RUNTIME_HOST_HASH_ARGS); install or repair that verifier and retry"; \
		return 20; \
	fi; \
	library_path="$(PDF_RUNTIME_HOST_LINK_DIR)/$(PDF_RUNTIME_HOST_LIBRARY)"; \
	if [ ! -f "$$library_path" ] || [ ! -r "$$library_path" ]; then \
		validation_error="invalid pinned host PDFium runtime file: $$library_path (expected sha256 $(PDF_RUNTIME_HOST_DIGEST), actual missing, non-file, or unreadable); run 'make check-rust-pdf-stage' and retry"; \
		return 10; \
	fi; \
	if digest_output=$$("$(ONNX_RUNTIME_HOST_HASH_PROGRAM)" $(ONNX_RUNTIME_HOST_HASH_ARGS) "$$library_path" 2>&1); then digest_status=0; else digest_status=$$?; fi; \
	actual_digest=$${digest_output%%[[:space:]]*}; \
	if [ "$$digest_status" -ne 0 ] || [ -z "$$actual_digest" ]; then \
		validation_error="could not checksum pinned host PDFium runtime file: $$library_path (expected sha256 $(PDF_RUNTIME_HOST_DIGEST), actual checksum input failure); run 'make check-rust-pdf-stage' and retry"; \
		return 10; \
	fi; \
	if [ "$$actual_digest" != "$(PDF_RUNTIME_HOST_DIGEST)" ]; then \
		validation_error="invalid pinned host PDFium runtime file: $$library_path (expected sha256 $(PDF_RUNTIME_HOST_DIGEST), actual $$actual_digest); run 'make check-rust-pdf-stage' and retry"; \
		return 10; \
	fi; \
	return 0; \
}
endef

REQUIRE_PDF_HOST_RUNTIME = $(REQUIRE_SUPPORTED_PDF_HOST); $(DEFINE_PDF_RUNTIME_VALIDATOR); if validate_pdf_runtime; then :; else validation_status=$$?; echo "$$validation_error" >&2; exit "$$validation_status"; fi

# uv is needed only by the goals that run it or the Python environment it
# builds. Those are named here, and every other goal parses without it. The
# list used to name the goals that did not need uv, so each new Rust-only
# target had to be added to it or it stopped parsing on a host without uv.
UV := $(shell command -v uv 2>/dev/null)
UV_GOALS := .installed uv.lock update versions pre-commit screen-ocr-rust-notices
ifndef UV
ifneq ($(filter $(UV_GOALS),$(MAKECMDGOALS)),)
$(error uv is not installed. Install it: curl -LsSf https://astral.sh/uv/install.sh | sh)
endif
endif

# --- Retired Python test rails ----------------------------------------------
define RETIRED_PYTHON_TEST_RAIL
	@echo "$(1): retired. Use the Rust test hierarchy documented in AGENTS.md." >&2
	@exit 1
endef

# TRANSPARENCY_GUARD and TRANSPARENCY_ACTIVATED have no call site or reader in
# this Makefile, and setting the flag publishes nothing. Transparency
# publication runs through `solstone-distribution journal-artifacts` and
# `solstone-distribution register-v2-origin`, which run the
# solpbc/solstone-transparency tools at the revision pinned in
# core/distribution/solstone-transparency-pin.json. See
# docs/release-evidence-contract.md.
TRANSPARENCY_ACTIVATED ?= 0
export TRANSPARENCY_ACTIVATED

define TRANSPARENCY_GUARD
	@echo "$(1): not a publish path; transparency publication runs through solstone-distribution journal-artifacts and register-v2-origin (see docs/release-evidence-contract.md)" >&2
	@exit 1
endef

# User bin directory for symlink (standard location, usually already in PATH)
USER_BIN := $(HOME)/.local/bin

.python-version-hash: FORCE
	@tmp_file=$$(mktemp); \
	python3 -c "import sys; print(sys.version_info[:2])" > "$$tmp_file"; \
	if [ ! -f $@ ] || ! cmp -s "$$tmp_file" $@; then mv "$$tmp_file" $@; else rm -f "$$tmp_file"; fi

# The native `solstone-core` binary is built by maturin from Rust sources that
# live OUTSIDE its package directory — packages/solstone-core/pyproject.toml
# points maturin at ../../core. So none of `.installed`'s other prerequisites
# move when native code changes: `.installed` stays satisfied, `uv sync` never
# runs, and .venv/bin/solstone-core keeps serving whatever was built at first
# install. Every Python test and check that shells out to that binary then
# exercises stale native bytes while reporting green. This stamp puts the Rust
# tree into the prerequisite chain; the `cache-keys` block in
# packages/solstone-core/pyproject.toml is what makes the `uv sync` this
# triggers actually rebuild. Hashed by content, not mtime, so a checkout or a
# touch that changes nothing does not force a reinstall. core/target/ is
# deliberately absent — the build writes it, so keying on it never settles.
.rust-core-hash: FORCE
	@tmp_file=$$(mktemp); \
	python3 -c 'import hashlib, pathlib; root = pathlib.Path("core"); pats = ("Cargo.toml", "Cargo.lock", "crates/**/Cargo.toml", "crates/**/*.rs", "fixtures/**/*"); paths = sorted({p for pat in pats for p in root.glob(pat) if p.is_file()}); print(hashlib.sha256(b"".join(str(p).encode() + b"\0" + p.read_bytes() + b"\0" for p in paths)).hexdigest())' > "$$tmp_file"; \
	if [ ! -f $@ ] || ! cmp -s "$$tmp_file" $@; then mv "$$tmp_file" $@; else rm -f "$$tmp_file"; fi

# Marker file to track installation
.installed: pyproject.toml uv.lock .python-version-hash .rust-core-hash
	@echo "Installing the Python development environment with uv..."
	$(UV) sync --group dev
	@touch .installed

# Generate lock file if missing
uv.lock: pyproject.toml
	$(UV) lock

# Coding-agent setup. Automation prefers this target over `install` and its
# contract is deliberately lean: the dependencies needed to EDIT the tree and
# run the unit gate, and nothing else. Host runtime provisioning and large
# artifact downloads stay in `install`.
#
# `make ci` is fmt + CI topology + Clippy + unit tests, all cargo, and none of
# those targets depends on `.installed`. The three ONNX crates are outside the
# unit gate via RUST_HOST_EXCLUDES, so the native runtime stages are `install`'s
# business, not this target's. A populated cargo registry is therefore the
# whole requirement -- and it must be populated, because the CI topology check
# runs `cargo run --locked --offline`.
.PHONY: agent-setup
agent-setup: ci-full-prep-cargo

# Retired. The journal installs from the distribution tree. Developers use
# cargo. Coding agents run `make agent-setup`. Remaining Python repo-maintenance
# scripts still depend on `.installed` and `uv sync`; do not treat this
# target's refusal as a regression those scripts caused.
# A zero-byte gitignored `.installed` predating the cut makes `.installed` a
# no-op on any machine that already ran it — `rm -f .installed` first or the
# tree lies.
install:
	@echo "Error: 'make install' is retired. Install the journal from the distribution tree; develop with cargo; coding agents run 'make agent-setup'." >&2
	@exit 1

# Staging the shared host runtime is BUILD-TIME tooling: it shells to Python, so
# it stays OUTSIDE both poisoned Rust gates, which cannot shell to an interpreter at
# all. Validate every required link and its pinned digest on every invocation;
# only invalid data invokes the existing staging operation. A healthy checkout
# is therefore a no-op, while a surviving directory can no longer hide a
# missing or corrupt library. Staging remains a single-writer operation, as it
# was before this target became a validator; validation and Cargo consumption
# are not an atomic snapshot.
check-rust-onnx-stage:
	@$(REQUIRE_CARGO)
	@set -u; \
	$(REQUIRE_SUPPORTED_ONNX_HOST); \
	$(DEFINE_ONNX_RUNTIME_VALIDATOR); \
	if validate_onnx_runtime "$(ONNX_RUNTIME_HOST_LINK_DIR)" "make check-rust-onnx-stage" false; then \
		echo "host ONNX Runtime verified at $(ONNX_RUNTIME_HOST_LINK_DIR)"; \
		exit 0; \
	else \
		validation_status=$$?; \
	fi; \
	if [ "$$validation_status" -eq 20 ]; then \
		echo "$$validation_error" >&2; \
		exit "$$validation_status"; \
	fi; \
	echo "$$validation_error" >&2; \
	echo "repairing the pinned host ONNX Runtime stage" >&2; \
	if ! $(SOLSTONE_DISTRIBUTION_ACQUIRE) acquire onnx --target $(ONNX_RUNTIME_HOST_TARGET) --package-dir target/runtime-package-staging/solstone-core-vad-analyze --receipt target/vad-analyze-runtime-provenance/$(ONNX_RUNTIME_HOST_TARGET).json; then \
		echo "failed to stage the pinned host ONNX Runtime" >&2; \
		exit 1; \
	fi; \
	if validate_onnx_runtime "$(ONNX_RUNTIME_HOST_LINK_DIR)" "make check-rust-onnx-stage" false; then \
		echo "host ONNX Runtime staged and verified at $(ONNX_RUNTIME_HOST_LINK_DIR)"; \
	else \
		validation_status=$$?; \
		echo "$$validation_error" >&2; \
		exit "$$validation_status"; \
	fi

# Staging PDFium fetches a digest-pinned archive and verifies a GitHub
# attestation, so it stays OUTSIDE both poisoned Rust gates. The runtime-loaded
# crate itself remains in ordinary host Cargo selection; only its real binary
# tests require this stage.
$(PDF_RUNTIME_HOST_LINK_DIR):
	$(SOLSTONE_DISTRIBUTION_ACQUIRE) acquire pdfium --target $(PDF_RUNTIME_HOST_TARGET) --package-dir target/runtime-package-staging/solstone-core-pdf --receipt target/pdfium-runtime-provenance/$(PDF_RUNTIME_HOST_TARGET).json

check-rust-pdf-stage:
	@$(REQUIRE_CARGO)
	@$(REQUIRE_SUPPORTED_PDF_HOST)
	$(SOLSTONE_DISTRIBUTION_ACQUIRE) acquire pdfium --target $(PDF_RUNTIME_HOST_TARGET) --package-dir target/runtime-package-staging/solstone-core-pdf --receipt target/pdfium-runtime-provenance/$(PDF_RUNTIME_HOST_TARGET).json
	@set -eu; $(REQUIRE_PDF_HOST_RUNTIME)
	@echo "host PDFium runtime staged and verified at $(PDF_RUNTIME_HOST_LINK_DIR)"

.PHONY: ci-prep-ffmpeg ci-full-prep ci-full-prep-cargo ci-full-prep-onnx ci-full-prep-pdf ci-full-prep-ios check-rust-ios-ready
.NOTPARALLEL: ci-full-prep
ci ci-contained ci-under-poison ci-prep-ffmpeg: export SOLSTONE_FFMPEG_SOURCE_ARCHIVE := $(FFMPEG_SOURCE_ARCHIVE)
ci ci-contained ci-under-poison ci-prep-ffmpeg: export SOLSTONE_DISTRIBUTION_OFFLINE := 1
ci-full ci-full-under-poison ci-full-prep ci-full-prep-cargo: export SOLSTONE_FFMPEG_SOURCE_ARCHIVE := $(FFMPEG_SOURCE_ARCHIVE)
ci-full ci-full-under-poison ci-full-prep ci-full-prep-cargo: export SOLSTONE_DISTRIBUTION_OFFLINE := 1
ci-full ci-full-under-poison ci-full-prep check-rust-distribution check-rust-distribution-under-poison: export SOLSTONE_DISTRIBUTION_ONNX_ARCHIVE_DIR := $(ONNX_RUNTIME_ARCHIVE_DIR)

# Preparation is the only CI surface allowed to fetch Cargo inputs or repair
# native runtime stages. The contained validation runners themselves stay
# offline.
ci-prep-ffmpeg:
	@$(REQUIRE_CARGO)
	$(SOLSTONE_DISTRIBUTION_ACQUIRE) acquire ffmpeg --dest $(FFMPEG_SOURCE_ARCHIVE)

ci-full-prep: ci-full-prep-cargo ci-full-prep-onnx ci-full-prep-pdf ci-full-prep-ios
	$(SOLSTONE_DISTRIBUTION_ACQUIRE) acquire catalog-inputs --target $(ONNX_RUNTIME_HOST_TARGET)
	$(SOLSTONE_DISTRIBUTION_ACQUIRE) acquire screen-ocr --target $(ONNX_RUNTIME_HOST_TARGET)

ci-full-prep-cargo: ci-prep-ffmpeg
	@$(REQUIRE_CARGO)
	cargo fetch --manifest-path $(RUST_MANIFEST) --locked
	@set -eu; for manifest in $(STANDALONE_LOCK_MANIFESTS); do \
		cargo fetch --manifest-path "$$manifest" --locked; \
	done
	cargo build --manifest-path $(RUST_MANIFEST) --workspace $(RUST_HOST_EXCLUDES) --locked
	$(SOLSTONE_CI_RUNNER) prebuild
	cargo check --manifest-path $(RUST_MANIFEST) $(RUST_NATIVE_ROUTINE_PACKAGES) --lib --bins --locked
	cargo test --manifest-path $(RUST_MANIFEST) $(RUST_NATIVE_ROUTINE_PACKAGES) --no-default-features --lib --no-run --locked

ci-full-prep-onnx:
	@$(MAKE) --no-print-directory CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 check-rust-onnx-stage

ci-full-prep-ios:
	@if [ "$$(uname -s)" = Darwin ]; then $(IOS_CROSS_BUILD) prepare "$(IOS_BUILD_DIR)"; else echo "ci-full-prep-ios: not run on $$(uname -s)"; fi

ci-full-prep-pdf:
	@$(MAKE) --no-print-directory CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 check-rust-pdf-stage

# Read-only native-runtime readiness checks. The runner may verify prepared
# inputs, but only the explicit prep targets above are allowed to repair them.
check-rust-onnx-ready:
	@set -eu; $(REQUIRE_ONNX_HOST_RUNTIME)
	@echo "host ONNX Runtime ready at $(ONNX_RUNTIME_HOST_LINK_DIR)"

# This is the tree's first proof that the helpers' compiled rpath actually
# resolves. Every other ONNX gate runs with $(VAD_ANALYZE_HOST_ORT_ENV), which
# supplies a loader override; this check deliberately does not rebuild because
# rebuilding would repair its own negative case.
build-sandbox-processing:
	@$(REQUIRE_CARGO)
	@set -eu; \
	target_dir="$(RUST_TARGET_DIR)"; \
	[ -n "$$target_dir" ] || { echo "build-sandbox-processing requires a non-empty RUST_TARGET_DIR" >&2; exit 2; }; \
	[ "$$target_dir" != / ] || { echo "build-sandbox-processing refuses RUST_TARGET_DIR=/" >&2; exit 2; }; \
	payload_dir="$$target_dir/lib/solstone-core-speakers-analyze"; \
	if [ -L "$$target_dir/lib" ]; then echo "build-sandbox-processing refuses symlinked target library directory: $$target_dir/lib" >&2; exit 1; fi; \
	if [ -L "$$payload_dir" ]; then echo "build-sandbox-processing refuses symlinked payload directory: $$payload_dir" >&2; exit 1; fi; \
	$(MAKE) --no-print-directory check-rust-onnx-stage; \
	$(VAD_ANALYZE_HOST_ORT_ENV) cargo build --manifest-path $(RUST_MANIFEST) -p solstone-core-speakers-analyze -p solstone-core-vad-analyze --locked; \
	rm -rf -- "$$payload_dir"; \
	mkdir -p "$$payload_dir"; \
	for library in $(ONNX_RUNTIME_HOST_LINK_NAMES); do \
		cp "$(ONNX_RUNTIME_HOST_LINK_DIR)/$$library" "$$payload_dir/$$library"; \
	done; \
	$(REQUIRE_SANDBOX_PROCESSING_PAYLOAD)

# A package around this checkout's own build, at $(RUST_TARGET_DIR)/dev-package.
# Backup, confidential processing and sound tagging run only verified members of
# the installed package beside the executable, so a checkout build refuses them;
# run the binaries from dev-package/bin instead (a sandbox does). Fetches the
# host target's pinned inputs into the catalog cache first, and carries the
# ONNX Runtime build-sandbox-processing staged, the pinned PDFium, and the
# independent screen OCR helper/model/private-runtime closure. Like the release
# producer, it checks the tracked screen OCR notices rather than rewriting them,
# so a fresh clone without a venv can build it.
# Private desktop builds use the same installed payload and launcher as the
# journal. Produce the helper before hashing that payload.
ifeq ($(JOURNAL_PDS),1)
PDS_FEATURE := --features solstone-core-convey-shell/journal-pds
dev-package: build-pds-helper
PDS_PACKAGE_ARGS := --pds-dir "$(RUST_TARGET_DIR)/pds-helper"
endif

.PHONY: build-pds-helper
build-pds-helper:
	python3 packaging/pds/build.py --out "$(RUST_TARGET_DIR)/pds-helper"

dev-package: check-screen-ocr-rust-notices build-shipped-features build-sandbox-processing $(PDF_RUNTIME_HOST_LINK_DIR)
	@$(REQUIRE_SUPPORTED_ONNX_HOST)
	@set -eu; $(REQUIRE_PDF_HOST_RUNTIME)
	$(SOLSTONE_DISTRIBUTION_ACQUIRE) acquire catalog-inputs --target $(ONNX_RUNTIME_HOST_TARGET)
	$(SOLSTONE_DISTRIBUTION_ACQUIRE) acquire screen-ocr --target $(ONNX_RUNTIME_HOST_TARGET)
	CARGO_TARGET_DIR="$(RUST_TARGET_DIR)" cargo build --manifest-path core/screen-ocr-helper/Cargo.toml --locked --release --target $(SCREEN_OCR_HELPER_HOST_TRIPLE)
	$(SOLSTONE_DISTRIBUTION) dev-package "$(RUST_TARGET_DIR)/dev-package" $(PDS_PACKAGE_ARGS) --bin-dir "$(RUST_TARGET_DIR)/debug" --runtime-root "$(RUST_TARGET_DIR)" --screen-ocr-helper-dir "$(SCREEN_OCR_HELPER_BUILD_DIR)" --source-commit "$$(git rev-parse HEAD)"

check-rust-sandbox-processing-build:
	@set -eu; \
	$(REQUIRE_SUPPORTED_ONNX_HOST); \
	$(REQUIRE_SANDBOX_PROCESSING_PAYLOAD); \
	for helper in solstone-core-speakers-analyze solstone-core-vad-analyze; do \
		helper_path="$(RUST_TARGET_DIR)/debug/$$helper"; \
		[ -x "$$helper_path" ] || { echo "sandbox processing helper is missing or not executable: $$helper_path; run 'make build-sandbox-processing' and retry" >&2; exit 1; }; \
	done; \
	if output=$$(env -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH "$(RUST_TARGET_DIR)/debug/solstone-core-speakers-analyze" </dev/null 2>&1); then \
		echo "solstone-core-speakers-analyze unexpectedly accepted an empty request" >&2; \
		exit 1; \
	else \
		run_status=$$?; \
	fi; \
	[ "$$run_status" -eq 64 ] || { echo "solstone-core-speakers-analyze exited $$run_status, expected usage exit 64" >&2; echo "$$output" >&2; exit 1; }; \
	case "$$output" in \
		*'"schema":"solstone-speaker-analyze-error-v1"'*'"reason":"malformed-request"'*) ;; \
		*) echo "solstone-core-speakers-analyze did not emit its malformed-request record" >&2; echo "$$output" >&2; exit 1 ;; \
	esac; \
	if output=$$(env -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH "$(RUST_TARGET_DIR)/debug/solstone-core-vad-analyze" </dev/null 2>&1); then \
		echo "solstone-core-vad-analyze unexpectedly accepted an empty request" >&2; \
		exit 1; \
	else \
		run_status=$$?; \
	fi; \
	[ "$$run_status" -eq 64 ] || { echo "solstone-core-vad-analyze exited $$run_status, expected usage exit 64" >&2; echo "$$output" >&2; exit 1; }; \
	case "$$output" in \
		*'"schema":"solstone-vad-error-v1"'*'"reason":"malformed-request"'*) ;; \
		*) echo "solstone-core-vad-analyze did not emit its malformed-request record" >&2; echo "$$output" >&2; exit 1 ;; \
	esac

check-rust-pdf-ready:
	@set -eu; $(REQUIRE_PDF_HOST_RUNTIME)
	@echo "host PDFium runtime ready at $(PDF_RUNTIME_HOST_LINK_DIR)"

# The ONNX-linked crates' own #[test]s. This runs INSIDE ci: it requires the
# staged runtime rather than building it, which is exactly the contract
# check-rust-shipped-binaries has carried since it started building the shipped
# helpers. Serialized to match check-rust-test -- three ONNX-linked suites
# loading models in parallel would measure the host, not the product.
check-rust-onnx-test:
	@$(REQUIRE_CARGO)
	@set -eu; \
	if [ "$(HOST_SYSTEM)" != "Linux" ]; then \
		echo "ONNX-linked crate tests: not run on $(HOST_SYSTEM); these helpers ship on Linux"; \
		exit 0; \
	fi; \
	$(REQUIRE_ONNX_HOST_RUNTIME); \
	$(VAD_ANALYZE_HOST_ORT_ENV) cargo test --manifest-path $(RUST_MANIFEST) $(ONNX_HOST_TEST_PACKAGES) --features full-tests --lib --bins --locked -- --test-threads=1

check-rust-pdf-test:
	@$(REQUIRE_CARGO)
	@set -eu; \
	if [ "$$(uname -s)" != "Linux" ]; then \
		echo "PDFium crate tests: not run on $$(uname -s); this helper ships only on Linux"; \
		exit 0; \
	fi; \
	$(REQUIRE_PDF_HOST_RUNTIME); \
	SOLSTONE_CORE_PDF_LIBRARY="$(PDF_RUNTIME_HOST_LINK_DIR)/$(PDF_RUNTIME_HOST_LIBRARY)" cargo test --manifest-path $(RUST_MANIFEST) -p solstone-core-pdf --features full-tests --locked -- --test-threads=1

# Retained name: check-rust-shipped-binaries' recovery message named it for
# months and it is in muscle memory. It now stages AND runs all three crates.
check-rust-vad-analyze-test: check-rust-onnx-stage check-rust-onnx-test

# One cargo fmt per crate, four at a time: the same files as `cargo fmt --all`
# (every workspace member plus the path-only evidence crate), without running
# 138 packages through rustfmt one after another.
check-rust-fmt:
	@$(REQUIRE_CARGO)
	ls -d core/crates/*/ | xargs -P 4 -I{} cargo fmt --manifest-path {}Cargo.toml -- --check

check-rust-msrv:
	@$(REQUIRE_CARGO)
	@$(REQUIRE_RUSTUP)
	@rustup toolchain list 2>/dev/null | grep -Eq '^1\.95\.0(-|[[:space:]])' || { echo "Rust toolchain 1.95.0 is required for the MSRV gate; run rustup toolchain install 1.95.0" >&2; exit 1; }
	@set -eu; \
		mkdir -p "$(RUST_TARGET_DIR)"; \
		msrv_parent=$$(cd "$(RUST_TARGET_DIR)" && pwd -P); \
		msrv_target=$$(mktemp -d "$$msrv_parent/ci-msrv-1.95.0-XXXXXX"); \
		set +e; \
		CARGO_TARGET_DIR="$$msrv_target" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 RUSTUP_TOOLCHAIN=1.95.0 \
			cargo check --manifest-path $(RUST_MANIFEST) --workspace $(RUST_HOST_EXCLUDES) --locked; \
		cargo_status=$$?; \
		set -e; \
		if $(CURDIR)/scripts/check_rust_target_live_use.sh "$$msrv_target" --cargo-environment; then \
			rm -rf -- "$$msrv_target"; \
		else \
			echo "MSRV target retained because a live process still uses it: $$msrv_target" >&2; \
		fi; \
		exit "$$cargo_status"

# The ONNX-linked packages are linted with the workspace: Clippy checks without
# linking, so their default production closure needs no staged runtime, and a
# separate pass for them alone re-checked a hundred shared dependencies under
# a narrower feature selection.
check-rust-clippy:
	@$(REQUIRE_CARGO)
	cargo clippy --manifest-path $(RUST_MANIFEST) --workspace --lib --bins --locked --offline -- -D warnings
	cargo clippy --manifest-path $(RUST_MANIFEST) $(RUST_NATIVE_ROUTINE_PACKAGES) --no-default-features --lib --locked --offline -- -D warnings

# Every classified package's suite features are linted in one workspace pass
# (package/feature pairs). One Cargo run per package re-checked the shared
# dependency graph each time and took most of the leg's time; each package's
# registry suite still builds it alone with exactly its own features.
check-rust-clippy-full:
	@$(REQUIRE_CARGO)
	@status=0; \
	if cargo clippy --manifest-path $(RUST_MANIFEST) --workspace $(RUST_HOST_EXCLUDES) --all-targets --locked -- -D warnings; then :; else status=$$?; fi; \
	classified=$$(mktemp); trap 'rm -f "$$classified"' 0; \
	$(SOLSTONE_CI_RUNNER) classified > "$$classified" || exit $$?; \
	features=$$(awk '{ n = split($$2, f, ","); for (i = 1; i <= n; i++) printf "%s/%s ", $$1, f[i] }' "$$classified"); \
	if cargo clippy --manifest-path $(RUST_MANIFEST) --workspace $(RUST_HOST_EXCLUDES) --features "$$features" --all-targets --locked -- -D warnings; then :; else child_status=$$?; [ "$$status" -ne 0 ] || status=$$child_status; fi; \
	if make --no-print-directory check-rust-classified-full-clippy-onnx; then :; else child_status=$$?; [ "$$status" -ne 0 ] || status=$$child_status; fi; \
	exit "$$status"







check-rust-classified-full-clippy-onnx:
	@$(REQUIRE_CARGO)
	cargo clippy --manifest-path $(RUST_MANIFEST) $(RUST_NATIVE_ROUTINE_PACKAGES) --features full-tests --all-targets --locked -- -D warnings

# Routine validation runs only in-process unit harnesses from workspace library
# and binary targets. A binary or library with no unit tests says `test = false`
# in its manifest and gets no harness: `solstone-ci unit-targets` names the
# rest, because `--bins` would build and run one for every binary regardless. This --lib --bins Clippy invocation does not select Cargo
# integration-test targets. `make ci` uses this Clippy command, while both
# public code commands use the unit target below; full validation selects its
# own registered evidence.
check-rust-unit:
	@$(REQUIRE_CARGO)
	@set -eu; \
	targets=$$($(SOLSTONE_CI_RUNNER) unit-targets $(RUST_ROUTINE_EXCLUDES)); \
	set -x; \
	cargo test --manifest-path $(RUST_MANIFEST) --workspace $(RUST_ROUTINE_EXCLUDES) --features glow-dev --lib $$targets --locked --offline --no-fail-fast
	cargo test --manifest-path $(RUST_MANIFEST) $(RUST_NATIVE_ROUTINE_PACKAGES) --no-default-features --lib --locked --offline --no-fail-fast

.PHONY: report-rust-code-evidence
RUST_CODE_EVIDENCE_CONTEXT ?=
ifeq ($(RUST_CODE_EVIDENCE_CONTEXT),ci)
RUST_CODE_EVIDENCE_VALID := 1
else ifeq ($(RUST_CODE_EVIDENCE_CONTEXT),test)
RUST_CODE_EVIDENCE_VALID := 1
else
RUST_CODE_EVIDENCE_VALID := 0
endif
report-rust-code-evidence:
	@test "$(RUST_CODE_EVIDENCE_VALID)" = 1 || { echo "report-rust-code-evidence is internal; run 'make test' or 'make ci'" >&2; exit 2; }
	@echo "Code evidence ran the selected library/binary unit harnesses."
	@echo "Runtime-free library unit tests ran for: $(filter-out -p,$(RUST_NATIVE_ROUTINE_PACKAGES))"
	@$(if $(filter ci,$(RUST_CODE_EVIDENCE_CONTEXT)),echo "Clippy ran on the default production library and binary targets for: $(filter-out -p,$(RUST_NATIVE_ROUTINE_PACKAGES))",echo "Clippy did not run. Run 'make ci' to run it.")
	@echo "Default-runtime workspace execution remains excluded for: $(filter-out --exclude,$(RUST_ROUTINE_EXCLUDES))"
	@echo "Not run for those packages: native linking or runtime execution, full same-crate tests, integrations, models, providers, inference, or platform evidence."
	@echo "Not run by this command: tests a package keeps behind its full-tests feature (processes, sockets, host tools, wall-clock waits); ci-full runs them through each package's registry suite."
	@echo "Not run: Cargo integration targets, doctests, native/runtime/platform, dependency-policy, package/release, and other ci-full registry evidence."
	@sh scripts/changed_area_commands.sh 2>/dev/null || echo "Changed-area commands: not computed (scripts/changed_area_commands.sh did not run)."

check-rust-doc:
	@$(REQUIRE_CARGO)
	# Backup-runtime already depends on assets. Test both in that graph, apart
	# from workspace users that enable backup-runtime/test-hooks or
	# assets/runtime-fetch-test and invalidate the compile-fail examples.
	cargo test --manifest-path $(RUST_MANIFEST) -p solstone-core-backup-runtime -p solstone-core-assets --doc --locked -- --test-threads=1
	cargo test --manifest-path $(RUST_MANIFEST) --workspace $(RUST_HOST_EXCLUDES) --exclude solstone-core-backup-runtime --exclude solstone-core-assets --doc --locked -- --test-threads=1

# In the routine and full gates the CI tools run without `-p`, so Cargo resolves
# their features across the workspace, as the Clippy, build, and unit steps do,
# and those steps reuse what the tools compiled. With `-p <tool>` Cargo resolves
# features for that one package: about 190 third-party crates were compiled for
# the tools with narrower features and then again for the workspace. Every other
# caller keeps `-p`, so the producer builds exactly the package it names.
ifneq ($(strip $(filter ci ci-contained ci-under-poison ci-prep-ffmpeg ci-full ci-full-under-poison ci-full-plan ci-full-prep ci-full-prep-cargo,$(MAKECMDGOALS))),)
export SOLSTONE_CI_ROUTINE := 1
endif
ifeq ($(SOLSTONE_CI_PREBUILT_BINS),1)
SOLSTONE_CI_RUNNER := $(RUST_TARGET_DIR)/debug/solstone-ci
SOLSTONE_DISTRIBUTION := cargo run --manifest-path $(RUST_MANIFEST) --bin solstone-distribution --locked --offline --
SOLSTONE_DISTRIBUTION_ACQUIRE := cargo run --manifest-path $(RUST_MANIFEST) --bin solstone-distribution --locked --
else ifeq ($(SOLSTONE_CI_ROUTINE),1)
SOLSTONE_CI_RUNNER := cargo run --manifest-path $(RUST_MANIFEST) --bin solstone-ci --locked --offline --
SOLSTONE_DISTRIBUTION := cargo run --manifest-path $(RUST_MANIFEST) --bin solstone-distribution --locked --offline --
SOLSTONE_DISTRIBUTION_ACQUIRE := cargo run --manifest-path $(RUST_MANIFEST) --bin solstone-distribution --locked --
else
SOLSTONE_CI_RUNNER := cargo run --manifest-path $(RUST_MANIFEST) -p solstone-core-repository-contracts --bin solstone-ci --locked --offline --
SOLSTONE_DISTRIBUTION := cargo run --manifest-path $(RUST_MANIFEST) -p solstone-core-distribution --bin solstone-distribution --locked --offline --
# Acquire is the only distribution surface allowed to fetch. The producer
# itself stays offline and consumes the files this writes.
SOLSTONE_DISTRIBUTION_ACQUIRE := cargo run --manifest-path $(RUST_MANIFEST) -p solstone-core-distribution --bin solstone-distribution --locked --
endif

# The helper has an independent lock and notice closure. Regenerate its notices
# and source index here when its lock or inventory changes.
screen-ocr-rust-notices:
	$(PYTHON) scripts/distribution_rust_notices.py --write --screen-ocr

# The release producer and dev-package can run from a fresh clone with no venv,
# and never rewrite tracked notices: they refuse stale ones instead.
check-screen-ocr-rust-notices:
	python3 scripts/distribution_rust_notices.py --check --screen-ocr

# Export selector values directly instead of interpolating them into a shell
# command. This preserves comma- or space-separated values literally and keeps
# metacharacters from becoming shell syntax.
export SOLSTONE_CI_SETS := $(SETS)
export SOLSTONE_CI_AREAS := $(AREAS)
export SOLSTONE_CI_PACKAGES := $(PACKAGES)
export SOLSTONE_CI_TARGETS := $(TARGETS)
export SOLSTONE_CI_RECEIPT := $(RECEIPT)
export AUDIT_ADVISORY_BUNDLE := $(AUDIT_ADVISORY_BUNDLE)
export AUDIT_ADVISORY_RECEIPT := $(AUDIT_ADVISORY_RECEIPT)
export AUDIT_ADVISORY_PUBKEY := $(AUDIT_ADVISORY_PUBKEY)
export AUDIT_ADVISORY_LOCATOR := $(AUDIT_ADVISORY_LOCATOR)

.PHONY: check-rust-ci-topology ci-full-plan check-rust-clippy-full check-rust-doc check-rust-onnx-ready check-rust-pdf-ready check-rust-registry-suite check-rust-registry-package

check-rust-ci-topology:
	@$(REQUIRE_CARGO)
	$(SOLSTONE_CI_RUNNER) validate

# The long-remux media corpus against this host's release FFmpeg build, as the
# Windows lane runs it: archive-pinned, offline, release profile.
.PHONY: check-rust-media-corpus
check-rust-media-corpus: export SOLSTONE_FFMPEG_SOURCE_ARCHIVE := $(FFMPEG_SOURCE_ARCHIVE)
check-rust-media-corpus: export SOLSTONE_DISTRIBUTION_OFFLINE := 1
check-rust-media-corpus: ci-prep-ffmpeg
	@$(REQUIRE_CARGO)
	cargo test --manifest-path $(RUST_MANIFEST) -p solstone-core-import-host --test import_host --features native-remux-corpus --release --locked --offline native_remux_ -- --test-threads=1

.PHONY: check-rust-distribution check-rust-distribution-under-poison check-rust-distribution-cleanroom check-systemd-test
check-rust-distribution: check-screen-ocr-rust-notices
	$(call run-rust-gate-under-poison,check-rust-distribution-under-poison,$(DISTRIBUTION_FORBIDDEN_TOOLS))

# Live Docker/Podman oracle over already-produced x86_64 artifacts. Set
# SOLSTONE_DISTRIBUTION_OUT, the captured SOLSTONE_CLEANROOM_BUILDER_ID, a
# SOLSTONE_DISTRIBUTION_BIN built in that baseline builder, and, for remote
# Docker, DOCKER_HOST explicitly.
check-rust-distribution-cleanroom:
	core/distribution/cleanroom.sh --self-test
	core/distribution/cleanroom.sh "$${SOLSTONE_DISTRIBUTION_OUT:-/var/tmp/solstone-distribution-out}"

# Live systemd --user install of produced linux-x86_64 packages. Requires
# SOLSTONE_DIST_DIR, LOCAL_THINKING_RECEIPT_DIR, and a working Docker/Podman
# daemon. This is the gate that observes Type=notify READY=1, drives the local
# model install through the resident portal, and exercises the real
# public-v1.0.22 crossover on both Debian/.deb and Fedora/.rpm. Explicit, not
# default make ci-full: it needs artifacts, a full model download, and
# privileged disposable containers.
check-systemd-test:
	@test -n "$$SOLSTONE_DIST_DIR" || { echo "check-systemd-test requires SOLSTONE_DIST_DIR (produced linux-x86_64 artifacts)" >&2; exit 2; }
	@test -n "$$LOCAL_THINKING_RECEIPT_DIR" || { echo "check-systemd-test requires LOCAL_THINKING_RECEIPT_DIR (new receipt directory)" >&2; exit 2; }
	SOLSTONE_DIST_DIR="$$SOLSTONE_DIST_DIR" $(MAKE) -C tests/systemd-test install
	SOLSTONE_DIST_DIR="$$SOLSTONE_DIST_DIR" $(MAKE) -C tests/systemd-test after-logout
	SOLSTONE_DIST_DIR="$$SOLSTONE_DIST_DIR" LOCAL_THINKING_RECEIPT_DIR="$$LOCAL_THINKING_RECEIPT_DIR" $(MAKE) -C tests/systemd-test local-thinking-install
	SOLSTONE_DIST_DIR="$$SOLSTONE_DIST_DIR" $(MAKE) -C tests/systemd-test legacy-upgrade
	SOLSTONE_DIST_DIR="$$SOLSTONE_DIST_DIR" $(MAKE) -C tests/systemd-test legacy-upgrade-v1022
	SOLSTONE_DIST_DIR="$$SOLSTONE_DIST_DIR" $(MAKE) -C tests/systemd-test release-crossover-v1022-deb
	SOLSTONE_DIST_DIR="$$SOLSTONE_DIST_DIR" $(MAKE) -C tests/systemd-test release-crossover-v1022-rpm

# AR_<triple>/RANLIB_<triple> must point at zig wrappers before this recipe
# invokes the producer: PATH poison covers `ar`, so cc/ffmpeg-sys-next/ort
# fallthrough must not find the shim.
SOLSTONE_DISTRIBUTION_TARGETS ?= linux-x86_64 linux-aarch64
SOLSTONE_DISTRIBUTION_PARALLEL ?= 1
SOLSTONE_DISTRIBUTION_BUILD_INPUTS ?=
export SOLSTONE_DISTRIBUTION_BUILD_INPUTS
check-rust-distribution-under-poison:
	@test "$$SOLSTONE_CI_POISONED" = 1 || { echo "check-rust-distribution-under-poison is internal; run 'make check-rust-distribution'" >&2; exit 2; }
	@$(REQUIRE_CARGO)
	@set -eu; \
	wrapper_dir=$$(mktemp -d); \
	log_dir=$$(mktemp -d); \
	trap 'rm -rf "$$wrapper_dir" "$$log_dir"' 0 1 2 15; \
	printf '%s\n' '#!/bin/sh' 'exec zig ar "$$@"' > "$$wrapper_dir/zigar"; \
	printf '%s\n' '#!/bin/sh' 'exec zig ranlib "$$@"' > "$$wrapper_dir/zigranlib"; \
	chmod 755 "$$wrapper_dir/zigar" "$$wrapper_dir/zigranlib"; \
	if [ -n "$${SOLSTONE_ZIG:-}" ]; then \
		zig_bin=$$SOLSTONE_ZIG; \
		if [ -d "$$zig_bin" ]; then zig_bin=$$zig_bin/zig; fi; \
		PATH="$$(dirname "$$zig_bin"):$$PATH"; \
		export PATH; \
	fi; \
	out_root=$${SOLSTONE_DISTRIBUTION_OUT:-/var/tmp/solstone-distribution-out}; \
	targets="$(SOLSTONE_DISTRIBUTION_TARGETS)"; \
	target_count=0; \
	for _t in $$targets; do target_count=$$((target_count + 1)); done; \
	test "$$target_count" -gt 0 || { echo "SOLSTONE_DISTRIBUTION_TARGETS must name at least one target" >&2; exit 2; }; \
	export \
		AR="$$wrapper_dir/zigar" \
		RANLIB="$$wrapper_dir/zigranlib" \
		AR_x86_64_unknown_linux_gnu="$$wrapper_dir/zigar" \
		RANLIB_x86_64_unknown_linux_gnu="$$wrapper_dir/zigranlib" \
		AR_aarch64_unknown_linux_gnu="$$wrapper_dir/zigar" \
		RANLIB_aarch64_unknown_linux_gnu="$$wrapper_dir/zigranlib" \
		AR_x86_64_unknown_linux_musl="$$wrapper_dir/zigar" \
		RANLIB_x86_64_unknown_linux_musl="$$wrapper_dir/zigranlib" \
		AR_aarch64_unknown_linux_musl="$$wrapper_dir/zigar" \
		RANLIB_aarch64_unknown_linux_musl="$$wrapper_dir/zigranlib"; \
	cargo build --manifest-path $(RUST_MANIFEST) -p solstone-core-distribution --bin solstone-distribution --locked --offline; \
	dist_bin="$(RUST_TARGET_DIR)/debug/solstone-distribution"; \
	run_target() { ( \
		t=$$1; \
		t_jobs=$$2; \
		if [ -n "$$t_jobs" ]; then \
			export CARGO_BUILD_JOBS="$$t_jobs"; \
		fi; \
		if [ -n "$${SOLSTONE_DISTRIBUTION_WORK:-}" ] && [ "$$target_count" -gt 1 ]; then \
			export SOLSTONE_DISTRIBUTION_WORK="$$SOLSTONE_DISTRIBUTION_WORK/$$t"; \
		fi; \
		if [ -n "$${SOLSTONE_DISTRIBUTION_BUILD_INPUTS:-}" ]; then \
			exec "$$dist_bin" produce "$$t" "$$out_root/$$t" --build-inputs "$$SOLSTONE_DISTRIBUTION_BUILD_INPUTS"; \
		else \
			exec "$$dist_bin" produce "$$t" "$$out_root/$$t"; \
		fi; \
	); }; \
	if [ "$(SOLSTONE_DISTRIBUTION_PARALLEL)" = "1" ] && [ "$$target_count" -gt 1 ]; then \
		cpus=$$(nproc 2>/dev/null || getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4); \
		jobs=$${CARGO_BUILD_JOBS:-$$((cpus / target_count))}; \
		if [ "$$jobs" -lt 1 ]; then jobs=1; fi; \
		echo "producing $$targets in parallel (CARGO_BUILD_JOBS=$$jobs each) under poison into $$out_root"; \
		pids=""; \
		for t in $$targets; do \
			( run_target "$$t" "$$jobs" >"$$log_dir/$$t.log" 2>&1 ) & \
			pids="$$pids $$!:$$t"; \
		done; \
		rc=0; \
		for entry in $$pids; do \
			pid=$${entry%%:*}; \
			t=$${entry#*:}; \
			if ! wait "$$pid"; then rc=1; fi; \
			cat "$$log_dir/$$t.log"; \
		done; \
		test "$$rc" -eq 0 || exit "$$rc"; \
	else \
		jobs=$${CARGO_BUILD_JOBS:-}; \
		echo "producing $$targets sequentially under poison into $$out_root"; \
		for t in $$targets; do \
			run_target "$$t" "$$jobs"; \
		done; \
	fi; \
	if [ -s "$${SOLSTONE_POISON_LOG:-}" ]; then \
		echo "poison log is not empty:" >&2; \
		cat "$$SOLSTONE_POISON_LOG" >&2; \
		exit 1; \
	fi; \
	echo "poison log empty"

ci-full-plan:
	@$(REQUIRE_CARGO)
	$(SOLSTONE_CI_RUNNER) plan

# Per-registry-entry wrappers preserve the native runtime contract while the
# runner keeps ownership of selection, timeout, logging, and aggregation.
# A registry suite's tests run one at a time unless core/ci/suites.toml
# declares test_threads for it; the runner then passes CI_TEST_THREADS.
CI_TEST_THREADS ?= 1
define run-registry-cargo
	@set -eu; \
	test -n "$(CI_PACKAGE)" || { echo "CI_PACKAGE is required" >&2; exit 2; }; \
	run_cargo() { \
		if [ -n "$(CI_FEATURES)" ]; then \
			cargo test --manifest-path $(RUST_MANIFEST) --locked --offline "$$@" --features "$(CI_FEATURES)" -- --test-threads=$(CI_TEST_THREADS); \
		else \
			cargo test --manifest-path $(RUST_MANIFEST) --locked --offline "$$@" -- --test-threads=$(CI_TEST_THREADS); \
		fi; \
	}; \
	run_action() { $(1); }; \
	case "$(CI_RUNTIME)" in \
		none) run_action ;; \
		onnx) $(REQUIRE_ONNX_HOST_RUNTIME); $(VAD_ANALYZE_HOST_ORT_ENV) run_action ;; \
		pdf) $(REQUIRE_PDF_HOST_RUNTIME); SOLSTONE_CORE_PDF_LIBRARY="$(PDF_RUNTIME_HOST_LINK_DIR)/$(PDF_RUNTIME_HOST_LIBRARY)" run_action ;; \
		*) echo "unknown CI_RUNTIME '$(CI_RUNTIME)'" >&2; exit 2 ;; \
	esac
endef

check-rust-registry-suite:
	@test -n "$(CI_TARGET)" || { echo "CI_TARGET is required" >&2; exit 2; }
	$(call run-registry-cargo,run_cargo -p "$(CI_PACKAGE)" --test "$(CI_TARGET)")

check-rust-registry-package:
	$(call run-registry-cargo,CI_PACKAGE="$(CI_PACKAGE)" CI_FEATURES="$(CI_FEATURES)" scripts/check_rust_registry_package.sh "$(RUST_MANIFEST)")

check-rust-test:
	@$(REQUIRE_CARGO)
	cargo test --manifest-path $(RUST_MANIFEST) --workspace $(RUST_HOST_EXCLUDES) --locked -- --test-threads=1
	@set -eu; classified=$$(mktemp); trap 'rm -f "$$classified"' 0; \
	$(SOLSTONE_CI_RUNNER) classified > "$$classified"; \
	while read -r package features runtime; do \
		$(MAKE) --no-print-directory check-rust-registry-package CI_PACKAGE="$$package" CI_FEATURES="$$features" CI_RUNTIME="$$runtime"; \
	done < "$$classified"







check-rust-journal-mcp-endpoint:
	@$(REQUIRE_CARGO)
	cargo test --manifest-path $(RUST_MANIFEST) -p solstone-core --features journal-mcp-endpoint,glow-dev --lib --bins --locked --offline --no-fail-fast -- --test-threads=1

.PHONY: check-rust-glow-variants
check-rust-glow-variants:
	@$(REQUIRE_CARGO)
	scripts/cargo-test-floor.sh --manifest-path $(RUST_MANIFEST) --locked --offline --lib \
		-p solstone-core-format -p solstone-core-ingest -p solstone-core-convey-shell \
		-p solstone-core-mcp-endpoint -p solstone-core-home -p solstone-core-records-web \
		-p solstone-core-transcripts-web -- glow
	scripts/cargo-test-floor.sh --manifest-path $(RUST_MANIFEST) --locked --offline \
		-p solstone-core-mcp-endpoint --features full-tests,test-hooks --lib \
		-- tile_reads::contract_tests::glows_discovery_matches_dispatch
	scripts/cargo-test-floor.sh --manifest-path $(RUST_MANIFEST) --locked --offline \
		-p solstone-core-entity --features full-tests --lib \
		-- faceprints::glow::disk_tests::owner_faceprint_active_tracks_live_glow_encoder_and_feature_gate
	scripts/cargo-test-floor.sh --manifest-path $(RUST_MANIFEST) --locked --offline \
		-p solstone-core-convey-shell --features glow-dev --test convey_speaker_contracts \
		-- speaker_evidence_regression_known_and_status_follow_current_labels

check-rust-embedded-speech:
	@$(REQUIRE_CARGO)
	@$(REQUIRE_ONNX_HOST_RUNTIME)
	$(VAD_ANALYZE_HOST_ORT_ENV) cargo test --manifest-path $(RUST_MANIFEST) -p solstone-core-transcribe --features full-tests,embedded --lib --locked --offline -- --test-threads=1

check-rust-describe-cli-stubs:
	@$(REQUIRE_CARGO)
	@set -eu; \
		if output="$$(cargo test --manifest-path $(RUST_MANIFEST) -p solstone-core-describe --features test-stubs --test cli --locked -- --test-threads=1 2>&1)"; then \
			cargo_status=0; \
		else \
			cargo_status=$$?; \
		fi; \
		printf '%s\n' "$$output"; \
		if [ "$$cargo_status" -ne 0 ]; then \
			exit "$$cargo_status"; \
		fi; \
		if [ -n "$${SOLSTONE_CI_CARGO_LOG:-}" ]; then \
			echo "check-rust-describe-cli-stubs: recording Cargo shim active (SOLSTONE_CI_CARGO_LOG is set); the leg ran but emits no test output, so the stub census is skipped for this traversal only"; \
			exit 0; \
		fi; \
		printf '%s\n' "$$output" | grep -F '0 filtered out' >/dev/null; \
		for test_name in \
			only_owner_fixable_refusals_emit_notifications \
			blocking_or_unknown_refusals_abort_without_an_artifact \
			describe_runs_one_session_and_promotes_an_analyzed_artifact \
			detection_failures_latch_after_one_attempt \
			detection_runs_for_unselected_media_and_preserves_unfiltered_objects \
			detection_secondary_gate_uses_secondary_label \
			session_submits_a_later_request_before_the_first_response \
			tier_one_temp_is_nonempty_before_atomic_promotion_and_is_removed_afterward \
			frames_only_matches_the_frozen_oracle \
			explicit_empty_journal_uses_defaults \
			frames_only_owner_debug_and_verbose_flags_are_noops \
			malformed_invocation_is_a_usage_error \
			version_names_libavcodec \
			decode_failures_use_exit_code_two \
			launch_failure_is_blocked_not_empty; do \
			printf '%s\n' "$$output" | grep -F "test $$test_name ... ok" >/dev/null; \
		done

# Deliberately manual: this runs the supervisor integration targets repeatedly
# under bounded CPU contention. Their printed verdicts, rather
# than Make's flattened nonzero exit code, distinguish FAILED from INCONCLUSIVE.
check-rust-race: build
	@$(REQUIRE_CARGO)
	@set -u; \
	case "$(RUST_RACE_RUNS)" in ''|*[!0-9]*) echo "check-rust-race: RUST_RACE_RUNS must be a positive integer" >&2; exit 2;; esac; \
	case "$(RUST_RACE_LOAD_JOBS)" in ''|*[!0-9]*) echo "check-rust-race: RUST_RACE_LOAD_JOBS must be a positive integer" >&2; exit 2;; esac; \
	if [ "$(RUST_RACE_RUNS)" -eq 0 ] || [ "$(RUST_RACE_LOAD_JOBS)" -eq 0 ]; then \
		echo "check-rust-race: RUST_RACE_RUNS and RUST_RACE_LOAD_JOBS must be positive" >&2; exit 2; \
	fi; \
	workdir=$$(mktemp -d "$${TMPDIR:-/var/tmp}/solstone-race-XXXXXX"); \
	load_pids=''; run_pids=''; \
	cleanup() { \
		status=$$?; trap - EXIT INT TERM; \
		for pid in $$run_pids $$load_pids; do kill "$$pid" 2>/dev/null || :; done; \
		for pid in $$run_pids $$load_pids; do wait "$$pid" 2>/dev/null || :; done; \
		rm -rf "$$workdir"; \
		exit "$$status"; \
	}; \
	trap cleanup EXIT; trap 'exit 130' INT TERM; \
	classifier="$(RUST_TARGET_DIR)/debug/solstone-core-race-classifier"; \
	if [ ! -x "$$classifier" ]; then echo "check-rust-race: FAILED: classifier was not built"; exit 1; fi; \
	job=1; while [ "$$job" -le "$(RUST_RACE_LOAD_JOBS)" ]; do (while :; do :; done) & load_pids="$$load_pids $$!"; job=$$((job + 1)); done; \
	run=1; while [ "$$run" -le "$(RUST_RACE_RUNS)" ]; do \
		( cargo test --manifest-path $(RUST_MANIFEST) -p solstone-core $(RUST_RACE_TEST_TARGETS) --locked --no-fail-fast -- --test-threads=1 > "$$workdir/run-$$run.log" 2>&1; status=$$?; printf '%s\n' "$$status" > "$$workdir/run-$$run.status" ) & \
		run_pids="$$run_pids $$!"; run=$$((run + 1)); \
	done; \
	for pid in $$run_pids; do wait "$$pid" || :; done; \
	for pid in $$load_pids; do kill "$$pid" 2>/dev/null || :; done; \
	for pid in $$load_pids; do wait "$$pid" 2>/dev/null || :; done; \
	load_pids=''; run_pids=''; \
	green=0; inconclusive=0; failed=0; failed_details=''; \
	run=1; while [ "$$run" -le "$(RUST_RACE_RUNS)" ]; do \
		if [ -f "$$workdir/run-$$run.status" ]; then status=$$(cat "$$workdir/run-$$run.status"); else status=125; fi; \
		verdict=$$("$$classifier" "$$workdir/run-$$run.log" "$$status" 2>&1); classifier_status=$$?; \
		if [ "$$classifier_status" -ne 0 ]; then verdict="FAILED: classifier infrastructure: $$verdict"; fi; \
		printf '%s\n' "check-rust-race: run $$run $$verdict"; \
		case "$$verdict" in \
			GREEN) ;; \
			*) echo "check-rust-race: --- run $$run evidence ---"; \
			   sed -n '/^failures:/,$$p' "$$workdir/run-$$run.log" 2>/dev/null | head -30; \
			   grep -E "panicked at|assertion|connection closed before" "$$workdir/run-$$run.log" 2>/dev/null | head -12; \
			   echo "check-rust-race: --- end run $$run evidence ---";; \
		esac; \
		case "$$verdict" in \
			GREEN) green=$$((green + 1));; \
			INCONCLUSIVE:*) inconclusive=$$((inconclusive + 1));; \
			FAILED:*) failed=$$((failed + 1)); failed_details="$$failed_details [run $$run: $${verdict#FAILED: }]";; \
			*) failed=$$((failed + 1)); failed_details="$$failed_details [run $$run: unexpected classifier verdict $$verdict]";; \
		esac; \
		run=$$((run + 1)); \
	done; \
	if [ "$$failed" -ne 0 ]; then \
		echo "check-rust-race: FAILED ($$failed hard-failed run(s); $$inconclusive inconclusive)$$failed_details"; exit 1; \
	elif [ "$$inconclusive" -ne 0 ]; then \
		echo "check-rust-race: INCONCLUSIVE ($$inconclusive of $(RUST_RACE_RUNS) run(s); 0 hard failures)"; exit 1; \
	else \
		echo "check-rust-race: GREEN ($$green of $(RUST_RACE_RUNS) run(s))"; \
	fi

# macOS is a core platform with parity to Linux as an acceptance criterion.
# This is deliberately native to the macOS SDK host. The unfiltered default-
# feature workspace command compiles every current and future member and target;
# feature-enabled follow-ons compile the classified same-crate product-test
# source that default features intentionally omit. There are no crate exclusions;
# a source that does not compile on macOS is work, not an excuse to narrow the gate.
check-rust-macos:
	@set -eu; \
	if [ "$(HOST_SYSTEM)" = "Linux" ] && [ -n "$(ONNX_RUNTIME_HOST_TARGET)" ]; then \
		echo "check-rust-macos: not run on $(HOST_SYSTEM)/$(HOST_ARCH); the full-workspace gate is native to the macOS SDK host"; \
		exit 0; \
	fi; \
	$(REQUIRE_SUPPORTED_ONNX_HOST); \
	if [ "$(HOST_SYSTEM)" != "Darwin" ]; then \
		echo "unsupported host for check-rust-macos: observed $(HOST_SYSTEM)/$(HOST_ARCH); supported execution host: Darwin/arm64" >&2; \
		exit 1; \
	fi; \
	$(REQUIRE_CARGO); \
	$(REQUIRE_ONNX_HOST_RUNTIME); \
	$(VAD_ANALYZE_HOST_ORT_ENV) cargo test --manifest-path core/Cargo.toml --workspace --all-targets --no-run --locked; \
	$(VAD_ANALYZE_HOST_ORT_ENV) cargo test --manifest-path core/Cargo.toml -p solstone-core-sol-link --features full-tests,test-hooks --lib --bins --no-run --locked; \
	$(VAD_ANALYZE_HOST_ORT_ENV) cargo test --manifest-path core/Cargo.toml -p solstone-core-convey-body --features full-tests --lib --bins --no-run --locked; \
	$(VAD_ANALYZE_HOST_ORT_ENV) cargo test --manifest-path core/Cargo.toml -p solstone-core-facets --features full-tests --lib --bins --no-run --locked; \
	$(VAD_ANALYZE_HOST_ORT_ENV) cargo test --manifest-path core/Cargo.toml -p solstone-core-describe --features full-tests --lib --bins --no-run --locked; \
	$(VAD_ANALYZE_HOST_ORT_ENV) cargo test --manifest-path core/Cargo.toml $(RUST_NATIVE_ROUTINE_PACKAGES) --features full-tests --all-targets --no-run --locked

# Linux cross-check of the Windows Rust cfg seam. Native C/C++ roots and
# sibling-owned backends are named in a self-expiring exclusion ledger; every
# remaining library and test package is checked separately for precise residue.
check-rust-windows:
	@$(REQUIRE_CARGO)
	@$(REQUIRE_RUSTUP)
	@rustup target list --installed 2>/dev/null | grep -qx "$(WINDOWS_TARGET)" || { echo "Rust target $(WINDOWS_TARGET) is required for the Windows gate; run rustup target add $(WINDOWS_TARGET)" >&2; exit 1; }
ifeq ($(SOLSTONE_CI_PREBUILT_BINS),1)
	"$(RUST_TARGET_DIR)/debug/solstone-windows-crosscheck" core/ci/windows-crosscheck.toml
else
	cargo run --manifest-path $(RUST_MANIFEST) --bin solstone-windows-crosscheck --locked --offline -- core/ci/windows-crosscheck.toml
endif

# Native Windows transport. The public repo carries the exact-tree bundle,
# source binding, and native runner; the box-local bootstrap lives outside this
# repo because it contains appliance paths. This target is intentionally not a
# ci-full prerequisite: it requires a real Windows host and is operator-run.
require-win-remote-host:
	@test -n "$(WIN_REMOTE_HOST)" || { echo "WIN_REMOTE_HOST is required (user@host)" >&2; exit 1; }

sync-win-host: require-win-remote-host
	@WIN_REMOTE_HOST="$(WIN_REMOTE_HOST)" GIT="$(GIT)" SCP="$(SCP)" sh scripts/sync-win-host.sh

win-host-ci: require-win-remote-host
	@WIN_REMOTE_HOST="$(WIN_REMOTE_HOST)" GIT="$(GIT)" SCP="$(SCP)" SSH="$(SSH)" sh scripts/win-host-ci.sh

win-host-ci-landing: require-win-remote-host
	@WIN_REMOTE_HOST="$(WIN_REMOTE_HOST)" GIT="$(GIT)" SCP="$(SCP)" SSH="$(SSH)" sh scripts/win-host-ci-landing.sh

# Final native Windows rail. This intentionally requires a clean commit and a
# disposable cloud host; win-host-ci remains the direct local development loop.
ci-full-windows:
ifneq ($(strip $(HOPPER_LID)),)
	@echo "ci-full-windows is not supported inside this automated build; use make ci." >&2; exit 2
else
	@command -v extro-windows-ci >/dev/null 2>&1 || { \
		echo "ci-full-windows requires extro-windows-ci on PATH" >&2; \
		exit 2; \
	}
	extro-windows-ci run --source "$(CURDIR)"
endif

# Compile/link the Android workspace with real pinned native dependencies.
# Opt-in: requires a Linux x86_64 builder and downloads toolchain/source inputs.
ANDROID_BUILD_DIR ?= $(CURDIR)/core/android-build
.PHONY: check-rust-android check-rust-android-prepared
check-rust-android:
	python3 scripts/android_cross_build.py --work-dir "$(ANDROID_BUILD_DIR)"

# Native preparation runs outside the contained Rust gate.
check-rust-android-prepared:
	/bin/bash scripts/check_android_cross_build.sh "$(ANDROID_BUILD_DIR)"

# Every invocation uses a new source/object/output directory. Verified downloads
# are reusable; the default desktop CI selection does not run these costly legs.
MOBILE_NATIVE_WORK_ROOT ?= $(CURDIR)/core/mobile-build
MOBILE_NATIVE_CACHE_DIR ?= $(MOBILE_NATIVE_WORK_ROOT)/downloads
MOBILE_NATIVE_JOBS ?= 6
.PHONY: build-mobile-android build-mobile-ios check-mobile-native-android check-mobile-native-ios check-mobile-native-driver
check-mobile-native-driver:
	python3 -m unittest discover -s core/distribution/mobile -p test_build.py -v
	python3 scripts/test_mobile_media.py
	python3 -O scripts/test_mobile_media.py
	python3 scripts/test_mobile_qwen.py
	python3 -O scripts/test_mobile_qwen.py
build-mobile-android: check-mobile-native-android
build-mobile-ios: check-mobile-native-ios
check-mobile-native-android: check-mobile-native-driver
	@set -eu; mkdir -p "$(MOBILE_NATIVE_WORK_ROOT)/android"; \
	run=$$(mktemp -d "$(MOBILE_NATIVE_WORK_ROOT)/android/run.XXXXXX"); \
	python3 scripts/mobile_native_build.py --platform android --work-dir "$$run/build" \
		--cache-dir "$(MOBILE_NATIVE_CACHE_DIR)" --jobs "$(MOBILE_NATIVE_JOBS)"
check-mobile-native-ios: check-mobile-native-driver
	@set -eu; mkdir -p "$(MOBILE_NATIVE_WORK_ROOT)/ios"; \
	run=$$(mktemp -d "$(MOBILE_NATIVE_WORK_ROOT)/ios/run.XXXXXX"); \
	python3 scripts/mobile_native_build.py --platform ios --work-dir "$$run/build" \
		--cache-dir "$(MOBILE_NATIVE_CACHE_DIR)" --jobs "$(MOBILE_NATIVE_JOBS)"

# Compile and link the whole workspace for an iOS device, plus the shipped
# journal-mcp-endpoint feature. Compilation support only: nothing is packaged,
# installed or run, and iOS process lifecycle stays unsupported in source.
# Inputs are prepared by ci-full-prep-ios; this gate only verifies them.
IOS_BUILD_DIR ?= $(CURDIR)/core/ios-build
override IOS_ONNX_RUNTIME_LIB_DIGEST := 4eb86d500c6994fea07f834c1fa632f1953302d30776195dc6b8e5a95800c3e3
IOS_CROSS_BUILD = IOS_ONNX_RUNTIME_LIB_DIGEST=$(IOS_ONNX_RUNTIME_LIB_DIGEST) /bin/bash scripts/ios_cross_build.sh
check-rust-ios:
	@$(REQUIRE_CARGO)
	@set -eu; \
	if [ "$$(uname -s)" != "Darwin" ]; then \
		echo "check-rust-ios: not run on $$(uname -s); the Apple SDK is a native macOS-host gate"; \
	else \
		$(REQUIRE_RUSTUP); \
		command -v xcrun >/dev/null 2>&1 || { echo "xcrun is required for the iOS gate; install Xcode and retry" >&2; exit 1; }; \
		xcrun --sdk iphoneos --show-sdk-path >/dev/null || { echo "the iPhoneOS SDK is required for the iOS gate; select a complete Xcode installation and retry" >&2; exit 1; }; \
		rustup target list --installed 2>/dev/null | grep -qx "$(IOS_TARGET)" || { echo "Rust target $(IOS_TARGET) is required for the iOS gate; run rustup target add $(IOS_TARGET)" >&2; exit 1; }; \
		$(IOS_CROSS_BUILD) check "$(IOS_BUILD_DIR)"; \
	fi

check-rust-ios-ready:
	@$(IOS_CROSS_BUILD) ready "$(IOS_BUILD_DIR)"

check-rust-deny:
	@$(REQUIRE_CARGO)
	cargo deny --manifest-path $(RUST_MANIFEST) --locked --offline check bans licenses sources

.PHONY: check-service-legacy-evidence service-legacy-evidence-capture
# Hand-run immutable-evidence regeneration. This deliberately has no `install`
# prerequisite: every leg is either stdlib Python, its own pinned interpreter
# acquisition, uv/maturin, or Cargo, and adding install would create unrelated
# journal/runtime side effects. It is intentionally not a CI prerequisite.
check-service-legacy-evidence:
	cargo fmt --manifest-path core/crates/solstone-core-service-legacy-evidence/Cargo.toml --all -- --check
	cargo clippy --manifest-path core/crates/solstone-core-service-legacy-evidence/Cargo.toml --all-targets --locked -- -D warnings
	cargo test --manifest-path core/crates/solstone-core-service-legacy-evidence/Cargo.toml --locked -- --test-threads=1

service-legacy-evidence-capture:
	@test -n "$(CAPTURE_INPUT)" || { echo "CAPTURE_INPUT=<pushed-commit> is required" >&2; exit 2; }
	python3 scripts/service_legacy_capture.py --capture-input "$(CAPTURE_INPUT)"

BUILD_CARGO_ARGS ?=

build:
	@$(REQUIRE_CARGO)
	cargo build --manifest-path $(RUST_MANIFEST) --workspace $(RUST_HOST_EXCLUDES) --locked $(BUILD_CARGO_ARGS)

# `build` with the solstone-core features shipped journals are built with, so a
# checkout runs the same solstone-core an owner runs. `extro-sandbox` builds
# this way. The list is core/distribution/shipped-core-features.txt, the same
# file the release builds read.
SHIPPED_CORE_FEATURES = $(shell sed 's/\#.*//' core/distribution/shipped-core-features.txt)
build-shipped-features: BUILD_CARGO_ARGS = $(PDS_FEATURE) $(addprefix --features solstone-core/,$(SHIPPED_CORE_FEATURES))
build-shipped-features: build

.PHONY: check-shipped-authorization
check-shipped-authorization:
	@test -n "$(strip $(SHIPPED_CORE_FEATURES))"
	cargo test --manifest-path $(RUST_MANIFEST) --locked --offline -p solstone-core -p solstone-core-convey-shell \
		$(addprefix --features solstone-core/,$(SHIPPED_CORE_FEATURES)) \
		--test convey_authorization_contracts -- --test-threads=4

# Build is necessary but not sufficient: these are the binaries delivered by
# the packaging leaves, and each must start successfully after the workspace
# build. Run the built binaries directly rather than `cargo run -p <pkg>` so
# each smoke check reuses the workspace build instead of recompiling its crate
# closure under single-package feature unification.
ifeq ($(SOLSTONE_CI_PREBUILT_BINS),1)
SHIPPED_BINARIES_PREREQ :=
else
SHIPPED_BINARIES_PREREQ := build
endif
check-rust-shipped-binaries: $(SHIPPED_BINARIES_PREREQ)
	@$(REQUIRE_CARGO)
	@if [ "$$(uname -s)" = "Linux" ]; then \
		$(REQUIRE_ONNX_HOST_RUNTIME); \
		$(VAD_ANALYZE_HOST_ORT_ENV) cargo build --manifest-path $(RUST_MANIFEST) -p solstone-core-speakers-analyze -p solstone-core-vad-analyze --locked; \
	fi
	"$(RUST_TARGET_DIR)/debug/solstone-core" --version >/dev/null
	"$(RUST_TARGET_DIR)/debug/solstone-core-journal" --version >/dev/null
	"$(RUST_TARGET_DIR)/debug/solstone-retention" --help >/dev/null
	"$(RUST_TARGET_DIR)/debug/solstone-core-sol" --version >/dev/null
	"$(RUST_TARGET_DIR)/debug/solstone-core-describe" --version >/dev/null
	"$(RUST_TARGET_DIR)/debug/solstone-core-pdf" --version >/dev/null
	@set -eu; \
	if [ "$$(uname -s)" != "Linux" ]; then \
		echo "Vulkan-probe smoke: not run on $$(uname -s); this wheel ships on Linux"; \
	else \
		"$(RUST_TARGET_DIR)/debug/solstone-core-vulkan-probe" --version >/dev/null; \
		"$(RUST_TARGET_DIR)/debug/solstone-core-parakeet-serve" --version >/dev/null; \
	fi
	@set -eu; \
	if output=$$("$(RUST_TARGET_DIR)/debug/solstone-core-depict" 2>&1); then \
		echo "solstone-core-depict unexpectedly accepted an empty invocation" >&2; \
		exit 1; \
	else \
		run_status=$$?; \
	fi; \
	[ "$$run_status" -eq 1 ] || { echo "solstone-core-depict smoke exited $$run_status, expected usage exit 1" >&2; echo "$$output" >&2; exit 1; }; \
	case "$$output" in \
		*'"schema":"solstone-depict-error-v1"'*'"reason":"malformed-request"'*) ;; \
		*) echo "solstone-core-depict smoke did not emit its malformed-request usage record" >&2; echo "$$output" >&2; exit 1 ;; \
	esac
	@set -eu; \
	if [ "$$(uname -s)" != "Linux" ]; then \
		echo "analysis-helper smoke: not run on $$(uname -s); these wheels ship on Linux"; \
	elif output=$$($(VAD_ANALYZE_HOST_ORT_ENV) "$(RUST_TARGET_DIR)/debug/solstone-core-speakers-analyze" </dev/null 2>&1); then \
		echo "solstone-core-speakers-analyze unexpectedly accepted an empty request" >&2; \
		exit 1; \
	else \
		run_status=$$?; \
	fi; \
	if [ "$$(uname -s)" = "Linux" ]; then \
		[ "$$run_status" -eq 64 ] || { echo "solstone-core-speakers-analyze smoke exited $$run_status, expected usage exit 64" >&2; echo "$$output" >&2; exit 1; }; \
		case "$$output" in \
			*'"schema":"solstone-speaker-analyze-error-v1"'*'"reason":"malformed-request"'*) ;; \
			*) echo "solstone-core-speakers-analyze did not emit its malformed-request record" >&2; echo "$$output" >&2; exit 1 ;; \
		esac; \
	fi
	@set -eu; \
	if [ "$$(uname -s)" != "Linux" ]; then \
		:; \
	elif output=$$($(VAD_ANALYZE_HOST_ORT_ENV) "$(RUST_TARGET_DIR)/debug/solstone-core-vad-analyze" </dev/null 2>&1); then \
		echo "solstone-core-vad-analyze unexpectedly accepted an empty request" >&2; \
		exit 1; \
	else \
		run_status=$$?; \
	fi; \
	if [ "$$(uname -s)" = "Linux" ]; then \
		[ "$$run_status" -eq 64 ] || { echo "solstone-core-vad-analyze smoke exited $$run_status, expected usage exit 64" >&2; echo "$$output" >&2; exit 1; }; \
		case "$$output" in \
			*'"schema":"solstone-vad-error-v1"'*'"reason":"malformed-request"'*) ;; \
			*) echo "solstone-core-vad-analyze did not emit its malformed-request record" >&2; echo "$$output" >&2; exit 1 ;; \
		esac; \
	fi

.PHONY: audit check-rust-release-manifest
check-rust-release-manifest:
	@$(REQUIRE_CARGO)
	@set -eu; \
	if [ -n "$${MANIFEST:-}" ] && [ -n "$${RELEASE_DIR:-}" ]; then \
		echo "release manifest: MANIFEST and RELEASE_DIR are mutually exclusive" >&2; exit 2; \
	elif [ -n "$${MANIFEST:-}" ]; then \
		$(SOLSTONE_CI_RUNNER) release-manifest-check --manifest "$${MANIFEST}"; \
	elif [ -n "$${RELEASE_DIR:-}" ]; then \
		$(SOLSTONE_CI_RUNNER) release-manifest-check --release-dir "$${RELEASE_DIR}"; \
	else \
		$(SOLSTONE_CI_RUNNER) release-manifest-check; \
	fi

audit: check-standalone-lockfiles
	@$(REQUIRE_CARGO)
	@set -eu; \
	[ -n "$${AUDIT_ADVISORY_BUNDLE:-}" ] || { echo "audit: AUDIT_ADVISORY_BUNDLE is required" >&2; exit 2; }; \
	[ -n "$${AUDIT_ADVISORY_RECEIPT:-}" ] || { echo "audit: AUDIT_ADVISORY_RECEIPT is required" >&2; exit 2; }; \
	[ -n "$${AUDIT_ADVISORY_PUBKEY:-}" ] || { echo "audit: AUDIT_ADVISORY_PUBKEY is required" >&2; exit 2; }; \
	[ -n "$${AUDIT_ADVISORY_LOCATOR:-}" ] || { echo "audit: AUDIT_ADVISORY_LOCATOR is required" >&2; exit 2; }; \
	$(SOLSTONE_CI_RUNNER) advisory-audit \
		--bundle "$${AUDIT_ADVISORY_BUNDLE}" \
		--receipt "$${AUDIT_ADVISORY_RECEIPT}" \
		--pubkey "$${AUDIT_ADVISORY_PUBKEY}" \
		--locator "$${AUDIT_ADVISORY_LOCATOR}"; \
	for manifest in $(STANDALONE_LOCK_MANIFESTS); do \
		printf 'Auditing standalone graph: %s\n' "$$manifest"; \
		$(SOLSTONE_CI_RUNNER) advisory-audit \
			--bundle "$${AUDIT_ADVISORY_BUNDLE}" \
			--receipt "$${AUDIT_ADVISORY_RECEIPT}" \
			--pubkey "$${AUDIT_ADVISORY_PUBKEY}" \
			--locator "$${AUDIT_ADVISORY_LOCATOR}" \
			--manifest-path "$$manifest" --config core/standalone-deny.toml; \
	done; \
	for pair in $(BUNDLED_FIXTURE_LOCK_POLICIES); do \
		lock="$${pair%%:*}"; \
		policy="$${pair#*:}"; \
		printf 'Auditing bundled fixture lock: %s (%s)\n' "$$lock" "$$policy"; \
		$(SOLSTONE_CI_RUNNER) advisory-audit \
			--bundle "$${AUDIT_ADVISORY_BUNDLE}" \
			--receipt "$${AUDIT_ADVISORY_RECEIPT}" \
			--pubkey "$${AUDIT_ADVISORY_PUBKEY}" \
			--locator "$${AUDIT_ADVISORY_LOCATOR}" \
			--fixture-lock "$$lock" --config "$$policy"; \
	done

# Re-vendor brand assets from the canonical brand source. CI verifies the
# committed output (it does not run brand-sync) — run this locally when the
# brand spec updates, then commit the diff. Pure copy: every asset below has a
# committed source in the brand tree, so no rasterizer is needed.
#
# SHELL_STATUS_SYNC copies every committed shell status file from identically
# named brand sources, including mark-connecting-animated because the connecting
# presentation references it. SHELL_STATUS_HELD is empty: nothing in this
# directory is held back from a brand-sync.
SHELL_STATUS_DIR  = core/crates/solstone-core-convey-shell/assets/static/sol-status
SHELL_STATUS_SYNC = mark:mark mark-attention:mark-attention mark-paused:mark-paused mark-offline:mark-offline mark-error:mark-error mark-connecting:mark-connecting mark-connecting-animated:mark-connecting-animated
SHELL_STATUS_HELD =

brand-sync:
	@test -n "$(BRAND_DIR)" || { echo "brand: BRAND_DIR is required — point it at your brand asset directory (BRAND_DIR=/path/to/brand make brand-sync)"; exit 1; }
	@test -d "$(BRAND_DIR)" || { echo "brand: BRAND_DIR=$(BRAND_DIR) not found"; exit 1; }
	@set -e; for pair in $(SHELL_STATUS_SYNC); do \
	  cp "$(BRAND_DIR)/$${pair#*:}.svg" "$(SHELL_STATUS_DIR)/$${pair%%:*}.svg"; \
	done
	cp "$(BRAND_DIR)/mark.svg"                    docs/static/mark.svg
	cp "$(BRAND_DIR)/png/mark-512.png"            docs/static/logo.png
	cp "$(BRAND_DIR)/web-favicon/favicon.ico"     favicon.ico
	cp "$(BRAND_DIR)/app-icon/png-transparent/app-icon-transparent-128.png" core/crates/solstone-core-mcp-endpoint/assets/app-icon-transparent-128.png
	cp "$(BRAND_DIR)/app-icon/png-transparent/app-icon-transparent-256.png" core/crates/solstone-core-mcp-endpoint/assets/app-icon-transparent-256.png
	@if [ -n "$(SHELL_STATUS_HELD)" ]; then echo "brand: held (not synced, intentionally divergent): $(SHELL_STATUS_HELD)"; fi
	@echo "brand: synced from $(BRAND_DIR)"

# Setup skill symlinks
skills:
	@$(RUST_BIN)/solstone-core-sol skills install --project journal --agent all

# Start local dev stack against fixture journal (no observers, no daily processing).
# Recipe is native-only; `build` is cargo. Do not reattach `.installed`.
dev: build
	$(TEST_ENV) PATH=$(CURDIR)/$(RUST_BIN):$$PATH $(RUST_BIN)/solstone-core-sol journal supervisor 0 --no-daily

# Start sandbox stack: fixture copy + background supervisor + readiness wait
sandbox: build
	@# Fail if sandbox already running
	@if [ -f .sandbox.pid ] && kill -0 $$(cat .sandbox.pid) 2>/dev/null; then \
		echo "Sandbox already running (PID $$(cat .sandbox.pid))"; \
		echo "Run 'make sandbox-stop' first."; \
		exit 1; \
	fi
	@# Clean up stale state from a previous crashed sandbox
	@if [ -f .sandbox.journal ]; then \
		rm -rf "$$(cat .sandbox.journal)" 2>/dev/null; \
		rm -f .sandbox.pid .sandbox.journal; \
	fi
	@# Copy fixtures to temp dir
	@SANDBOX_JOURNAL=$$(mktemp -d /tmp/solstone-sandbox-XXXXXX); \
	cp -r tests/fixtures/journal/* "$$SANDBOX_JOURNAL/"; \
	echo "$$SANDBOX_JOURNAL" > .sandbox.journal; \
	echo "Sandbox journal: $$SANDBOX_JOURNAL"; \
	: "Boot supervisor in background"; \
	SOLSTONE_JOURNAL="$$SANDBOX_JOURNAL" SANDBOX_PATH="$(CURDIR)/$(RUST_BIN):$$PATH" SANDBOX_LOG="$$SANDBOX_JOURNAL/health/service.log" SOLSTONE_BIN="$(CURDIR)/$(RUST_BIN)/solstone-core-sol" \
		$(SHELL) scripts/start_sandbox_supervisor.sh > .sandbox.pid; \
	echo "Supervisor PID: $$(cat .sandbox.pid)"; \
	: "Poll for readiness"; \
	echo "Waiting for services..."; \
	READY=false; \
	for i in $$(seq 1 20); do \
		if SOLSTONE_JOURNAL="$$SANDBOX_JOURNAL" $(RUST_BIN)/solstone-core-sol journal health > /dev/null 2>&1; then \
			READY=true; \
			break; \
		fi; \
		sleep 1; \
	done; \
	if [ "$$READY" = "false" ]; then \
		echo "Readiness timeout - killing supervisor"; \
		kill $$(cat .sandbox.pid) 2>/dev/null || true; \
		rm -rf "$$SANDBOX_JOURNAL" .sandbox.pid .sandbox.journal; \
		exit 1; \
	fi; \
	CONVEY_PORT=$$(cat "$$SANDBOX_JOURNAL/health/convey.port" 2>/dev/null); \
	echo ""; \
	echo "Sandbox is ready!"; \
	echo "  Convey: http://localhost:$$CONVEY_PORT/"; \
	echo "  Journal: $$SANDBOX_JOURNAL"; \
	echo "  Stop:   make sandbox-stop"

# Stop sandbox: terminate supervisor, clean up temp dir and state files
sandbox-stop:
	@if [ ! -f .sandbox.pid ]; then \
		echo "No sandbox running."; \
		exit 0; \
	fi; \
	PID=$$(cat .sandbox.pid); \
	echo "Stopping supervisor (PID $$PID)..."; \
	kill "$$PID" 2>/dev/null || true; \
	: "Wait up to 5s for clean shutdown"; \
	for i in $$(seq 1 10); do \
		kill -0 "$$PID" 2>/dev/null || break; \
		sleep 0.5; \
	done; \
	kill -9 "$$PID" 2>/dev/null || true; \
	if [ -f .sandbox.journal ]; then \
		SANDBOX_JOURNAL=$$(cat .sandbox.journal); \
		rm -rf "$$SANDBOX_JOURNAL"; \
		echo "Removed $$SANDBOX_JOURNAL"; \
	fi; \
		rm -f .sandbox.pid .sandbox.journal; \
		echo "Sandbox stopped."

.PHONY:

# Install and verify local ML models
install-models:
	@test -x "$(RUST_BIN)/solstone-core-sol" || { echo "missing $(RUST_BIN)/solstone-core-sol; run make build first" >&2; exit 1; }
	$(RUST_BIN)/solstone-core-sol journal install-models

# Build the standalone MLX helper with its Metal resource bundle.
MLX_HELPER_DIR := core/crates/solstone-core-local/mlx-helper
.PHONY: mlx-helper mlx-helper-clean
mlx-helper:
	@test "$$(uname -s)/$$(uname -m)" = Darwin/arm64 || { echo "mlx-helper requires macOS on arm64" >&2; exit 1; }
	cd $(MLX_HELPER_DIR) && xcodebuild -scheme mlx-helper -destination 'platform=macOS,arch=arm64' -configuration Release -derivedDataPath DerivedData -skipPackagePluginValidation -skipMacroValidation -onlyUsePackageVersionsFromResolvedFile ENABLE_CODE_COVERAGE=NO CLANG_COVERAGE_MAPPING=NO build
	@test -x $(MLX_HELPER_DIR)/DerivedData/Build/Products/Release/mlx-helper
	@test -d $(MLX_HELPER_DIR)/DerivedData/Build/Products/Release/mlx-swift_Cmlx.bundle
	@echo "binary: $$(pwd)/$(MLX_HELPER_DIR)/DerivedData/Build/Products/Release/mlx-helper"
	@echo "Metal resources: $$(pwd)/$(MLX_HELPER_DIR)/DerivedData/Build/Products/Release/mlx-swift_Cmlx.bundle"

mlx-helper-clean:
	rm -rf $(MLX_HELPER_DIR)/DerivedData $(MLX_HELPER_DIR)/.build $(MLX_HELPER_DIR)/.swiftpm

# Build the parakeet helper binary (macOS/arm64 only, requires Xcode CLT)
parakeet-helper:
	cd core/crates/solstone-core-transcribe/parakeet-helper && swift build -c release
	@echo "built: $$(pwd)/core/crates/solstone-core-transcribe/parakeet-helper/.build/release/parakeet-helper"

# Remove parakeet helper build artifacts
parakeet-helper-clean:
	rm -rf core/crates/solstone-core-transcribe/parakeet-helper/.build core/crates/solstone-core-transcribe/parakeet-helper/.swiftpm

# Build a signed/notarized macOS Apple Silicon platform wheel
# (Darwin/arm64 only; requires Xcode CLT, Developer ID cert, and the
# `sol-pbc-notary` notarytool keychain profile in sol-signing.keychain-db).
# `uv build` runs in its own PEP 517 isolated env, so this target intentionally
# does not depend on `.installed` — the wheel build is fully decoupled from
# the dev venv install state.
ifeq ($(shell uname -s)/$(shell uname -m),Darwin/arm64)
endif

# Remove the staged helper copy under _bin/
# Test environment - use fixtures journal for all tests
TEST_ENV = SOLSTONE_JOURNAL=tests/fixtures/journal

# Venv tool shortcuts
PYTEST := $(VENV_BIN)/pytest

format-check:
	cargo fmt --manifest-path $(RUST_MANIFEST) --all -- --check

test:
	@$(MAKE) --no-print-directory check-rust-unit
	@$(MAKE) --no-print-directory RUST_CODE_EVIDENCE_CONTEXT=test report-rust-code-evidence

check-journal-device-sim:
	python3 -m unittest discover -s tools/journal_device_sim/tests -p 'test_*.py' -v

.PHONY: check-talent-fault-sim
check-talent-fault-sim:
	python3 -m unittest discover -s tools/talent_fault_sim/tests -p 'test_*.py' -v

# Standing installed-candidate E2E suite (offline unit tests + explicit artifact gate).
# Reachable by name outside Rust-only ci-under-poison.
INSTALLED_E2E_PLATFORM ?= linux
INSTALLED_E2E_SUITE ?= smoke
INSTALLED_E2E_TARGET ?=
INSTALLED_E2E_ARGS ?=

.PHONY: check-installed-e2e-unit check-installed-e2e
check-installed-e2e-unit:
	python3 -B -m unittest discover -s e2e/installed -p 'test_*.py' -v

check-installed-e2e:
	@test -n "$$SOLSTONE_DIST_DIR" || { echo "check-installed-e2e requires SOLSTONE_DIST_DIR (built distribution artifacts)" >&2; exit 2; }
	@test -n "$$INSTALLED_E2E_RECEIPT_DIR" || { echo "check-installed-e2e requires INSTALLED_E2E_RECEIPT_DIR (new receipt directory)" >&2; exit 2; }
	python3 -B e2e/installed/run_installed_e2e.py \
		--platform "$(INSTALLED_E2E_PLATFORM)" \
		--suite "$(INSTALLED_E2E_SUITE)" \
		$(if $(INSTALLED_E2E_TARGET),--target "$(INSTALLED_E2E_TARGET)") \
		--dist-dir "$$SOLSTONE_DIST_DIR" \
		--out "$$INSTALLED_E2E_RECEIPT_DIR" \
		$(INSTALLED_E2E_ARGS)

# Focused installer-facing proof for the shell record parser and route-lock handoff.
# It is deliberately reachable by name but is not part of the routine CI/test gates.
check-distribution-route-protocol:
	@$(REQUIRE_CARGO)
	cargo build --manifest-path $(RUST_MANIFEST) -p solstone-core -p solstone-core-journal-bin --locked
	SOLSTONE_ROUTE_JOURNAL_BIN="$(RUST_BIN)/solstone-core-journal" SOLSTONE_ROUTE_CORE_BIN="$(RUST_BIN)/solstone-core" sh core/distribution/route-record.test.sh

# Fast, no-cargo-build installer-shell gate for install.sh + its .release
# contract (gate G20). Reachable by name; not part of ci/ci-full.
check-install-fast:
	@$(REQUIRE_CARGO)
	sh core/distribution/install.test.sh

test-cov:
	$(call RETIRED_PYTHON_TEST_RAIL,$@)

test-integration:
	$(call RETIRED_PYTHON_TEST_RAIL,$@)

test-performance:
	$(call RETIRED_PYTHON_TEST_RAIL,$@)

test-app:
	$(call RETIRED_PYTHON_TEST_RAIL,$@)

test-only:
	$(call RETIRED_PYTHON_TEST_RAIL,$@)

format:
	cargo fmt --manifest-path $(RUST_MANIFEST) --all

# Clean build artifacts and cache files
clean:
	@$(REQUIRE_CARGO)
	@if [ "$(CLEAN_FORCE)" = "1" ]; then \
		echo "CLEAN_FORCE=1: skipping live-use census"; \
	else \
		$(CURDIR)/scripts/check_rust_target_live_use.sh "$(RUST_TARGET_DIR)"; \
	fi
	@echo "Cleaning build artifacts and cache files..."
	cargo clean --manifest-path $(RUST_MANIFEST)
	rm -rf build/ dist/ *.egg-info/
	rm -rf .pytest_cache/ .coverage
	rm -rf journal/.agents/ journal/.claude/
	find . -type d -name "__pycache__" -exec rm -rf {} + 2>/dev/null || true
	find . -type f -name "*.pyc" -delete
	find . -type f -name "*.pyo" -delete
	find . -type f -name ".DS_Store" -delete
	rm -f .installed

# The Journal app for macOS lives in platforms/macos: its own Swift package and
# Makefile, built and released on a Mac (Swift 6, Xcode, the sol-signing keychain).
# Nothing in `make ci`, `ci-full` or `build` touches it. These delegates run its
# entrypoints from the repository root; release targets stay in its Makefile.
.PHONY: macos-app-ci macos-app-build macos-app-dev macos-app-integration-native
macos-app-ci:
	$(MAKE) -C platforms/macos ci

macos-app-build:
	$(MAKE) -C platforms/macos build

macos-app-dev:
	$(MAKE) -C platforms/macos journal-app-dev

macos-app-integration-native:
	$(MAKE) -C platforms/macos integration-native

# Follow installed service logs
service-logs:
	$(RUST_BIN)/solstone-core-sol journal service logs -f

uninstall:
	@echo "Error: 'make uninstall' is disabled. Use 'solstone journal setup --clean-uninstall' to remove setup-managed runtime files or 'solstone skills uninstall' to remove the agent skill." >&2
	@exit 1

FORCE:

# Clean everything and reinstall
clean-install: clean
	rm -rf $(VENV) .installed
	@echo "Error: 'make clean-install' is retired with 'make install'. Recreate a Python tooling venv with 'uv sync --group dev' only if a remaining script still needs it." >&2
	@exit 1

CI_FORBIDDEN_INTERPRETERS := python python3 pytest ruff uv
DISTRIBUTION_FORBIDDEN_TOOLS := $(CI_FORBIDDEN_INTERPRETERS) maturin pip pipx setuptools twine dpkg-deb rpmbuild ar rpm tar cpio curl wget
# A gate never reads a terminal: stdin is /dev/null, so a test whose code asks
# a question when a terminal is there cannot wait on one when the gate is run
# from an interactive shell.
define run-rust-gate-under-poison
	@set -eu; \
	if [ "$(HOST_SYSTEM)" = Darwin ] && [ -n "$(filter ci-under-poison ci-full-under-poison,$(1))" ]; then \
		soft=$$(ulimit -Sn); hard=$$(ulimit -Hn); \
		if [ "$$soft" != unlimited ] && [ "$$soft" -lt 8192 ] && { [ "$$hard" = unlimited ] || [ "$$hard" -ge 8192 ]; }; then \
			ulimit -Sn 8192; \
		fi; \
	fi; \
	shim_dir=$$(mktemp -d); \
	trap 'rm -rf "$$shim_dir"' 0 1 2 15; \
	export SOLSTONE_POISON_LOG="$$shim_dir/poison.log"; \
	for interpreter in $(if $(strip $(2)),$(2),$(CI_FORBIDDEN_INTERPRETERS)); do \
		printf '%s\n' '#!/bin/sh' \
			'if [ -n "$${SOLSTONE_POISON_LOG:-}" ]; then printf "%s %s\n" "$$0" "$$*" >> "$$SOLSTONE_POISON_LOG"; fi' \
			'echo "Rust gate invoked a forbidden interpreter: $$0 $$*" >&2' \
			'exit 97' > "$$shim_dir/$$interpreter"; \
		chmod 755 "$$shim_dir/$$interpreter"; \
	done; \
	PATH="$$shim_dir:$$PATH" SOLSTONE_CI_POISONED=1 SOLSTONE_POISON_LOG="$$shim_dir/poison.log" \
		$(MAKE) CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 $(1) < /dev/null
endef

# Test scratch space inside the contained Linux gate is memory-backed: the unit
# suite's temporary journals exercise durable-write paths, and fsync to a shared
# disk was most of its runtime. The build tree stays on disk (it is bound from
# RUST_TARGET_DIR below), so only test scratch files count against this cap.
CI_TMPFS_BYTES ?= 4294967296
.PHONY: ci ci-contained ci-under-poison ci-full ci-full-under-poison
ci: ci-prep-ffmpeg
ifeq ($(HOST_SYSTEM),Linux)
	@set -eu; \
	command -v bwrap >/dev/null 2>&1 || { echo "bubblewrap is required for contained Linux CI; install bwrap and retry" >&2; exit 1; }; \
	mkdir -p "$(RUST_TARGET_DIR)"; \
	sandbox_root=$$(mktemp -d /var/tmp/solstone-ci-XXXXXX); \
	trap 'rm -rf -- "$$sandbox_root"' 0 1 2 15; \
	mkdir -p "$$sandbox_root/empty"; \
	bwrap --die-with-parent --new-session --unshare-net --unshare-pid --unshare-ipc --unshare-uts \
		--ro-bind / / --proc /proc --dev /dev \
		--size $(CI_TMPFS_BYTES) --tmpfs /tmp --ro-bind "$$sandbox_root/empty" /run \
		--size $(CI_TMPFS_BYTES) --tmpfs /var/tmp --dir /var/tmp/home \
		--ro-bind "$(CURDIR)" "$(CURDIR)" --bind "$(RUST_TARGET_DIR)" "$(RUST_TARGET_DIR)" \
		--chdir "$(CURDIR)" --setenv HOME /var/tmp/home --setenv TMPDIR /var/tmp \
		--setenv CARGO_HOME "$(CI_CARGO_HOME)" --setenv RUSTUP_HOME "$(CI_RUSTUP_HOME)" \
		--setenv CARGO_TARGET_DIR "$(RUST_TARGET_DIR)" \
		--setenv CARGO_INCREMENTAL 0 --setenv CARGO_PROFILE_DEV_DEBUG 0 \
		--setenv CARGO_NET_OFFLINE true --setenv SOLSTONE_CI_CONTAINED 1 \
		$(MAKE) --no-print-directory ci-contained CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
else
	$(call run-rust-gate-under-poison,ci-under-poison)
endif

ci-contained:
	@test "$${SOLSTONE_CI_CONTAINED:-}" = 1 || { echo "ci-contained is internal; run 'make ci'" >&2; exit 2; }
	$(call run-rust-gate-under-poison,ci-under-poison)

ci-under-poison:
	@test "$$SOLSTONE_CI_POISONED" = 1 || { echo "ci-under-poison is internal; run 'make ci'" >&2; exit 2; }
	@if [ -f core/crates/solstone-core-journal-app/ui/app.js ]; then \
	  node --check --input-type=module < core/crates/solstone-core-journal-app/ui/app.js && \
	  node --check --input-type=module < core/crates/solstone-core-journal-app/ui/mark.js; \
	fi
	@$(MAKE) check-standalone-lockfiles
	@$(MAKE) check-journal-window-catalog
	@$(MAKE) check-journal-cli-catalog
	@$(MAKE) check-windows-app-catalog
	@$(MAKE) check-rust-fmt
	@$(MAKE) check-rust-ci-topology
	@$(SOLSTONE_DISTRIBUTION) check-build-features
	@$(MAKE) check-rust-clippy
	@$(MAKE) check-rust-unit
	@if sh scripts/standalone_check_unchanged.sh core/screen-ocr-helper; then \
	  echo "Screen OCR helper: unchanged against origin/main, so its format, Clippy and unit checks did not run. make check-rust-screen-ocr-helper runs them."; \
	else \
	  $(MAKE) check-rust-screen-ocr-helper; \
	fi
	@$(MAKE) check-rust-i18n-catalog
	@$(MAKE) --no-print-directory RUST_CODE_EVIDENCE_CONTEXT=ci report-rust-code-evidence

# Resolve every standalone Cargo graph too: workspace-only CI cannot see their
# local dependency edges drift. Locked metadata checks without building a target.
# Together, STANDALONE_LOCK_MANIFESTS and BUNDLED_FIXTURE_LOCK_POLICIES must
# partition every tracked *Cargo.lock (case-insensitive) except core/Cargo.lock
# (the workspace gates run --locked) and core/vendor/ (upstream locks cargo
# never resolves); the check fails when they disagree.
STANDALONE_LOCK_MANIFESTS := \
	core/screen-ocr-helper/Cargo.toml \
	core/speech-worker-helper/Cargo.toml \
	core/crates/solstone-core-service-legacy-evidence/Cargo.toml \
	tools/android-runtime/native/Cargo.toml \
	tools/ios-runtime/appraisal-helper/Cargo.toml \
	tools/ios-runtime/native/Cargo.toml \
	tools/i18n/extract/Cargo.toml \
	tools/i18n/Cargo.toml \
	tools/local_thinking_install/helper/Cargo.toml \
	tools/mobile-audio/Cargo.toml \
	tools/mobile-qwen-engine/Cargo.toml \
	tools/mobile-serving/Cargo.toml \
	tools/mobile-serving/client/Cargo.toml
# Bundled lockfiles without an adjacent Cargo.toml (pinned copies of external
# build inputs), paired as <lock-path>:<policy-path> for advisory auditing.
BUNDLED_FIXTURE_LOCK_POLICIES := \
	core/crates/solstone-core-distribution/fixtures/nvattest-windows-build/regorus-Cargo.lock:core/nvattest-fixture-deny.toml
.PHONY: check-standalone-lockfiles
check-standalone-lockfiles:
	@set -eu; \
	expected_standalone=""; \
	for manifest in $(STANDALONE_LOCK_MANIFESTS); do \
		case "$$manifest" in \
			*/Cargo.toml) lock="$${manifest%Cargo.toml}Cargo.lock" ;; \
			Cargo.toml) lock="Cargo.lock" ;; \
			*) printf 'STANDALONE_LOCK_MANIFESTS entry does not end in Cargo.toml: %s\n' "$$manifest" >&2; exit 1 ;; \
		esac; \
		expected_standalone="$$expected_standalone $$lock"; \
	done; \
	expected_fixtures=""; \
	for pair in $(BUNDLED_FIXTURE_LOCK_POLICIES); do \
		case "$$pair" in \
			*:*) ;; \
			*) printf 'BUNDLED_FIXTURE_LOCK_POLICIES entry must be <lock>:<policy>: %s\n' "$$pair" >&2; exit 1 ;; \
		esac; \
		lock="$${pair%%:*}"; \
		policy="$${pair#*:}"; \
		if [ -z "$$lock" ] || [ -z "$$policy" ]; then \
			printf 'BUNDLED_FIXTURE_LOCK_POLICIES entry has empty lock or policy: %s\n' "$$pair" >&2; exit 1; \
		fi; \
		expected_fixtures="$$expected_fixtures $$lock"; \
	done; \
	if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then \
		tracked_locks=$$(git ls-files | awk '$$0 == "core/Cargo.lock" || index($$0, "core/vendor/") == 1 { next } { n = split($$0, p, "/"); b = tolower(p[n]); if (length(b) >= 10 && substr(b, length(b) - 9) == "cargo.lock") print $$0 }'); \
		tracked_flat=" $$(echo $$tracked_locks) "; \
		drift=0; \
		for lock in $$tracked_locks; do \
			in_standalone=0; in_fixture=0; \
			case "$$expected_standalone " in *" $$lock "*) in_standalone=1 ;; esac; \
			case "$$expected_fixtures " in *" $$lock "*) in_fixture=1 ;; esac; \
			if [ "$$in_standalone" = 1 ] && [ "$$in_fixture" = 1 ]; then \
				printf 'Tracked lockfile listed in both STANDALONE_LOCK_MANIFESTS and BUNDLED_FIXTURE_LOCK_POLICIES: %s\n' "$$lock" >&2; drift=1; \
			elif [ "$$in_standalone" = 0 ] && [ "$$in_fixture" = 0 ]; then \
				printf 'Tracked lockfile not in STANDALONE_LOCK_MANIFESTS or BUNDLED_FIXTURE_LOCK_POLICIES: %s\n' "$$lock" >&2; drift=1; \
			fi; \
		done; \
		for manifest in $(STANDALONE_LOCK_MANIFESTS); do \
			lock="$${manifest%Cargo.toml}Cargo.lock"; \
			case "$$tracked_flat" in *" $$lock "*) ;; \
			*) printf 'STANDALONE_LOCK_MANIFESTS entry has no tracked Cargo.lock: %s\n' "$$manifest" >&2; drift=1 ;; esac; \
		done; \
		for pair in $(BUNDLED_FIXTURE_LOCK_POLICIES); do \
			lock="$${pair%%:*}"; \
			policy="$${pair#*:}"; \
			case "$$tracked_flat" in *" $$lock "*) ;; \
			*) printf 'BUNDLED_FIXTURE_LOCK_POLICIES entry has no tracked lockfile: %s\n' "$$lock" >&2; drift=1 ;; esac; \
			if ! git ls-files --error-unmatch "$$policy" >/dev/null 2>&1; then \
				printf 'BUNDLED_FIXTURE_LOCK_POLICIES policy is not tracked: %s\n' "$$policy" >&2; drift=1; \
			fi; \
			adj_manifest="$$(dirname "$$lock")/Cargo.toml"; \
			if [ -e "$$adj_manifest" ] || git ls-files --error-unmatch "$$adj_manifest" >/dev/null 2>&1; then \
				printf 'BUNDLED_FIXTURE_LOCK_POLICIES lockfile has adjacent Cargo.toml (move to STANDALONE_LOCK_MANIFESTS): %s\n' "$$lock" >&2; drift=1; \
			fi; \
		done; \
		test "$$drift" = 0; \
	else \
		echo "Not a Git work tree: lockfile inventory not compared; checking the listed graphs and fixture files only"; \
		for pair in $(BUNDLED_FIXTURE_LOCK_POLICIES); do \
			lock="$${pair%%:*}"; \
			policy="$${pair#*:}"; \
			test -f "$$lock" || { printf 'Missing bundled fixture lockfile: %s\n' "$$lock" >&2; exit 1; }; \
			test -f "$$policy" || { printf 'Missing bundled fixture policy: %s\n' "$$policy" >&2; exit 1; }; \
			adj_manifest="$$(dirname "$$lock")/Cargo.toml"; \
			if [ -e "$$adj_manifest" ]; then \
				printf 'BUNDLED_FIXTURE_LOCK_POLICIES lockfile has adjacent Cargo.toml: %s\n' "$$lock" >&2; exit 1; \
			fi; \
		done; \
	fi; \
	stale=""; \
	for manifest in $(STANDALONE_LOCK_MANIFESTS); do \
		printf 'Checking locked standalone graph: %s\n' "$$manifest"; \
		cargo metadata --manifest-path "$$manifest" --locked --offline --format-version 1 >/dev/null || stale="$$stale $$manifest"; \
	done; \
	if [ -n "$$stale" ]; then \
		printf '\nStale standalone lockfiles:\n' >&2; \
		for manifest in $$stale; do printf '  %s\n' "$$manifest" >&2; done; \
		printf 'Refresh each one (never cargo update -p, which re-resolves unrelated crates):\n' >&2; \
		printf '  for m in%s; do cargo metadata --manifest-path "$$m" --offline --format-version 1 >/dev/null; done\n' "$$stale" >&2; \
		exit 1; \
	fi

# HOPPER_LID is set by the external build orchestrator that runs isolated
# automated build tasks. The name is that tool's contract and cannot be
# renamed here; the message below is ours, so it does not repeat it.
ci-full:
ifneq ($(strip $(HOPPER_LID)),)
	@echo "ci-full is not supported inside this automated build; make ci is the only pass needed." >&2; exit 2
else
ifneq ($(strip $(SOLSTONE_CI_CLOUD)),)
ifneq ($(SOLSTONE_CI_CLOUD),1)
$(error SOLSTONE_CI_CLOUD must be exactly 1 when set)
endif
	@command -v extro-cloud-ci >/dev/null 2>&1 || { \
		echo "SOLSTONE_CI_CLOUD=1 requires extro-cloud-ci on PATH" >&2; \
		exit 2; \
	}
	extro-cloud-ci run --source "$(CURDIR)"
else
	$(call run-rust-gate-under-poison,ci-full-under-poison)
endif
endif

ci-full-under-poison:
	@test "$$SOLSTONE_CI_POISONED" = 1 || { echo "ci-full-under-poison is internal; run 'make ci-full'" >&2; exit 2; }
	$(SOLSTONE_CI_RUNNER) run

verify: ci
	@echo "Verification complete."

watch:
	$(call RETIRED_PYTHON_TEST_RAIL,$@)

coverage:
	$(call RETIRED_PYTHON_TEST_RAIL,$@)

# Update all dependencies to latest versions
update: .installed
	@echo "Updating all dependencies to latest versions..."
	$(UV) lock -U
	$(UV) sync
	@echo "Done. All packages updated to latest."


# Show installed package versions
versions: .installed
	@echo "=== Python version ==="
	$(PYTHON) --version
	@echo ""
	@echo "=== Key package versions ==="
	@$(UV) pip list | grep -E "^(pytest|ruff|Flask|numpy|Pillow|openai|anthropic)" || true

# Install pre-commit hooks (if using pre-commit)
pre-commit: .installed
	@$(UV) pip show pre-commit >/dev/null 2>&1 || { echo "Installing pre-commit..."; $(UV) pip install pre-commit; }
	$(VENV_BIN)/pre-commit install
	@echo "Pre-commit hooks installed!"

# SPL git dependency pin guard
check-spl-dependency-pin:
	python3 scripts/check_spl_dependency_pin.py

build-native-sol-inventory:
	python3 scripts/build_native_sol_inventory.py

check-native-sol-inventory:
	python3 scripts/build_native_sol_inventory.py --check

check-native-sol-architecture:
	python3 scripts/check_native_sol_architecture.py

contract:
	cargo run --quiet --manifest-path $(RUST_MANIFEST) -p solstone-core --bin solstone-core --locked -- contract build

# No .installed: both recipes are cargo-only now that the verb is native, and
# the prerequisite was the last thing dragging a Python venv bootstrap into a
# target that needs no interpreter.
#
# check-contract-parity is gone with the reference it compared against. It ran
# solstone.think.contract.journal beside the native builder and diffed the two
# renderings; that module was deleted with the rest of the Python tree, so the
# target had one side left and could only ever fail. Nothing invoked it -- no
# gate, no suite, no other recipe -- which is why it survived its own oracle.
check-contract:
	cargo run --quiet --manifest-path $(RUST_MANIFEST) -p solstone-core --bin solstone-core --locked -- contract check

# category_registry.json is retired. Native describe-categories is the source;
# the Python generator wrote a file nothing reads.
core-fixtures:
	@echo "category registry is native (solstone-core-describe-categories); nothing to generate." >&2

.PHONY: check-rust-screen-ocr-helper
check-rust-screen-ocr-helper:
	CARGO_TARGET_DIR="$(RUST_TARGET_DIR)/screen-ocr-helper" cargo fmt --manifest-path core/screen-ocr-helper/Cargo.toml -- --check
	CARGO_TARGET_DIR="$(RUST_TARGET_DIR)/screen-ocr-helper" cargo clippy --manifest-path core/screen-ocr-helper/Cargo.toml --all-targets --locked --offline -- -D warnings
	CARGO_TARGET_DIR="$(RUST_TARGET_DIR)/screen-ocr-helper" cargo test --manifest-path core/screen-ocr-helper/Cargo.toml --lib --locked --offline

.PHONY: check-rust-i18n-catalog
check-rust-i18n-catalog:
	CARGO_TARGET_DIR="$(RUST_TARGET_DIR)/i18n-catalog" cargo fmt --manifest-path tools/i18n/Cargo.toml -- --check
	CARGO_TARGET_DIR="$(RUST_TARGET_DIR)/i18n-catalog" cargo clippy --manifest-path tools/i18n/Cargo.toml --all-targets --locked --offline -- -D warnings
	CARGO_TARGET_DIR="$(RUST_TARGET_DIR)/i18n-catalog" cargo test --manifest-path tools/i18n/Cargo.toml --lib --locked --offline

JOURNAL_WINDOW_CATALOG = CARGO_TARGET_DIR="$(RUST_TARGET_DIR)/i18n-catalog" cargo run --quiet --manifest-path tools/i18n/Cargo.toml --locked --offline -- targets i18n/catalog --channel production --target rust --target classic --no-cases
JOURNAL_WINDOW_CATALOG_DEV = CARGO_TARGET_DIR="$(RUST_TARGET_DIR)/i18n-catalog" cargo run --quiet --manifest-path tools/i18n/Cargo.toml --locked --offline -- targets i18n/catalog --channel development --fallback-stale --target rust --target classic --no-cases

.PHONY: journal-window-catalog journal-window-catalog-dev check-journal-window-catalog
journal-window-catalog:
	$(JOURNAL_WINDOW_CATALOG) --out i18n/generated/window

journal-window-catalog-dev:
	$(JOURNAL_WINDOW_CATALOG_DEV) --out i18n/generated/window

check-journal-window-catalog:
	@set -eu; \
	mkdir -p "$(RUST_TARGET_DIR)"; \
	check_dir=$$(mktemp -d "$(RUST_TARGET_DIR)/journal-catalog.XXXXXX"); \
	trap 'rm -rf "$$check_dir"' 0 1 2 15; \
	if ! $(JOURNAL_WINDOW_CATALOG) --out "$$check_dir/window" || \
	   ! diff -qr i18n/generated/window "$$check_dir/window"; then \
		echo "Journal window catalog is stale. Refresh source revisions if needed, then run make journal-window-catalog." >&2; \
		exit 1; \
	fi

JOURNAL_CLI_COMPILER = CARGO_TARGET_DIR="$(RUST_TARGET_DIR)/i18n-catalog" cargo run --quiet --manifest-path tools/i18n/Cargo.toml --locked --offline
JOURNAL_LAUNCHER_COPY = $(JOURNAL_CLI_COMPILER) --example journal-launcher -- production
JOURNAL_LAUNCHER_COPY_DEV = $(JOURNAL_CLI_COMPILER) --example journal-launcher -- development --fallback-stale
JOURNAL_CLI_CATALOG = $(JOURNAL_CLI_COMPILER) -- targets i18n/cli --channel production --target rust --no-cases
JOURNAL_CLI_CATALOG_DEV = $(JOURNAL_CLI_COMPILER) -- targets i18n/cli --channel development --fallback-stale --target rust --no-cases

.PHONY: journal-cli-catalog journal-cli-catalog-dev check-journal-cli-catalog
journal-cli-catalog:
	$(JOURNAL_CLI_CATALOG) --out i18n/generated/cli
	$(JOURNAL_LAUNCHER_COPY)

journal-cli-catalog-dev:
	$(JOURNAL_CLI_CATALOG_DEV) --out i18n/generated/cli
	$(JOURNAL_LAUNCHER_COPY_DEV)

check-journal-cli-catalog:
	@set -eu; \
	mkdir -p "$(RUST_TARGET_DIR)"; \
	check_dir=$$(mktemp -d "$(RUST_TARGET_DIR)/journal-catalog.XXXXXX"); \
	trap 'rm -rf "$$check_dir"' 0 1 2 15; \
	if ! $(JOURNAL_CLI_CATALOG) --out "$$check_dir/cli" || \
	   ! diff -qr i18n/generated/cli "$$check_dir/cli" || \
	   ! $(JOURNAL_LAUNCHER_COPY) --check; then \
		echo "Journal CLI catalog is stale. Refresh source revisions if needed, then run make journal-cli-catalog." >&2; \
		exit 1; \
	fi

WINDOWS_APP_CATALOG = CARGO_TARGET_DIR="$(RUST_TARGET_DIR)/i18n-catalog" cargo run --quiet --manifest-path tools/i18n/Cargo.toml --locked --offline -- targets i18n/windows-app --channel production --target rust --target classic
WINDOWS_APP_CATALOG_DEV = CARGO_TARGET_DIR="$(RUST_TARGET_DIR)/i18n-catalog" cargo run --quiet --manifest-path tools/i18n/Cargo.toml --locked --offline -- targets i18n/windows-app --channel development --fallback-stale --target rust --target classic

.PHONY: windows-app-catalog windows-app-catalog-dev check-windows-app-catalog dev-catalogs pseudo-locale-cli-win pseudo-locale-web
windows-app-catalog:
	$(WINDOWS_APP_CATALOG) --out i18n/generated/windows-app

windows-app-catalog-dev:
	$(WINDOWS_APP_CATALOG_DEV) --out i18n/generated/windows-app

dev-catalogs: journal-window-catalog-dev journal-cli-catalog-dev windows-app-catalog-dev

pseudo-locale-cli-win:
	python3 -B scripts/pseudo_locale_cli_win.py --strict

pseudo-locale-web:
	python3 -B scripts/pseudo_locale_web.py --strict

check-windows-app-catalog:
	@set -eu; \
	mkdir -p "$(RUST_TARGET_DIR)"; \
	check_dir=$$(mktemp -d "$(RUST_TARGET_DIR)/journal-catalog.XXXXXX"); \
	trap 'rm -rf "$$check_dir"' 0 1 2 15; \
	if ! $(WINDOWS_APP_CATALOG) --out "$$check_dir/window" || \
	   ! diff -qr i18n/generated/windows-app "$$check_dir/window"; then \
		echo "Windows journal app catalog is stale. Refresh source revisions if needed, then run make windows-app-catalog." >&2; \
		exit 1; \
	fi

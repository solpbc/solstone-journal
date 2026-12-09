<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# Speech worker helper source and build directions

The optional native speech worker is a standalone Cargo workspace located at
`core/speech-worker-helper` in the public `solstone-journal` repository:
[solstone-journal repository](https://github.com/solpbc/solstone-journal).

Source commit: UNSTAMPED

Its preferred source form is the checked-in Rust source
(`core/speech-worker-helper` and its path dependency
`core/crates/solstone-core-speech-wire`, with workspace metadata from
`core/Cargo.toml`), C++ shim source, `Cargo.toml`, `Cargo.lock`, `recipe.toml`,
`indic-required-operators.config`, and `patches/kaldi-hmm-gmm-msvc-md.patch` at
that commit. Each packaged binary component archive also includes `recipe.toml`
beside this file. Build this helper with its own manifest and lockfile; do not
add its native C++ build edges to `core/Cargo.toml`.

## Default offline protocol check (no native C++ inputs required)

```sh
cargo test --manifest-path core/speech-worker-helper/Cargo.toml --no-default-features --locked --offline
```

When compiled without `--features native-sherpa`, the binary fails closed with
`ErrorCode::RuntimeLoadFailed` on `OpenRequest` rather than touching any ambient
ONNX Runtime library.

## Native component build (`--features native-sherpa`)

Helper-specific upstream archives, Unix ONNX Runtime wheels, revisions, and
SHA-256 digests are pinned in `recipe.toml` (with Windows ONNX Runtime CMake
dependencies in `core/distribution/onnx-windows-inputs.toml` and host build tool
archives in `core/distribution/builder-inputs.toml`). The repository toolchain
version is `rustc 1.97.1` (from `rust-toolchain.toml`); each binary component
ships `RUST-STD-NOTICES.txt` matching the exact `rustc` version that compiled
its worker binary.

### 1. `sherpa-onnx` v2.0.3 static CPU build (offline, zero FetchContent network access)

Configure `sherpa-onnx` v2.0.3 with `-DSHERPA_ONNX_ENABLE_C_API=ON`,
`-DSHERPA_ONNX_ENABLE_BINARY=OFF`, `-DSHERPA_ONNX_ENABLE_TESTS=OFF`,
`-DSHERPA_ONNX_ENABLE_PORTAUDIO=OFF`, `-DSHERPA_ONNX_ENABLE_WEBSOCKET=OFF`,
`-DSHERPA_ONNX_ENABLE_TTS=OFF`, `-DSHERPA_ONNX_ENABLE_SPEAKER_DIARIZATION=OFF`,
`-DSHERPA_ONNX_ENABLE_GPU=OFF`, `-DSHERPA_ONNX_ENABLE_DIRECTML=OFF`,
`-DSHERPA_ONNX_USE_PRE_INSTALLED_ONNXRUNTIME_IF_AVAILABLE=ON`, and
`-DBUILD_SHARED_LIBS=OFF`, with `-DORT_API_MANUAL_INIT=1` (and
`-DSHERPA_ONNX_DISABLE_COREML` on macOS) via compiler definitions. Set `SHERPA_ONNXRUNTIME_INCLUDE_DIR` and `SHERPA_ONNXRUNTIME_LIB_DIR` to the
pinned ONNX Runtime headers and library directory (on Windows, set
`SHERPA_ONNXRUNTIME_LIB_DIR` to the zero-import stub directory below), and place
all pinned FetchContent archives from `recipe.toml` in the CMake build directory
so `sherpa-onnx` resolves every dependency locally with zero network access (or
pre-extract them into `_deps/<name>-src` if passing
`-DFETCHCONTENT_FULLY_DISCONNECTED=ON`).

Two upstream CMake details apply to offline builds:

1. **Eigen 5.0.1 (MPL-2.0):** `kaldi-native-fbank` v1.23.1, `kaldi-decoder`
   v0.4.0, and `kaldi-hmm-gmm` v1.2.1 each invoke `include(eigen)`, which pulls
   `eigen` 5.0.1 from
   `https://gitlab.com/libeigen/eigen/-/archive/5.0.1/eigen-5.0.1.tar.gz`
   (SHA-256 `e9c326dc8c05cd1e044c71f30f1b2e34a6161a3b6ecf445d56b53ff1669e3dec`).
   Under MPL-2.0 §3.2, the corresponding unmodified Eigen 5.0.1 Source Code Form
   remains governed by MPL-2.0 and is available at
   [Eigen 5.0.1 source](https://gitlab.com/libeigen/eigen/-/tree/5.0.1).
2. **Windows MSVC `/MD` alignment:** Pass `-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreadedDLL`,
   `-DSHERPA_ONNX_USE_STATIC_CRT=OFF`, `-DPython3_EXECUTABLE=<python>`, and
   `-Dlocation_onnxruntime_lib2=<path/to/stub-dir/onnxruntime.lib>` alongside
   `SHERPA_ONNXRUNTIME_LIB_DIR=<path/to/stub-dir>` (using a zero-import stub
   `onnxruntime.lib` so `solstone-speech-worker.exe` does not statically import
   `onnxruntime.dll`),
   and apply `core/speech-worker-helper/patches/kaldi-hmm-gmm-msvc-md.patch`
   (SHA-256 `961bdde21ee6491fe5eba6733dd27a68fecd0f416597172ee047e038176791ec`)
   to `kaldi-hmm-gmm` v1.2.1 `CMakeLists.txt` (preimage SHA-256
   `7b68f5f90159cce557247ad27180b7c58cbd27af2c8dd9ecf29e167a8016de51`) so all
   static archives compile with `/MD` and link consistently against the
   unmodified app-local Microsoft Visual C++ 14.44.35112 runtime DLLs
   (`msvcp140.dll`, `msvcp140_1.dll`, `vcruntime140.dll`, plus
   `vcruntime140_1.dll` on x64; never re-signed or modified, separately noticed
   in `MSVC-NOTICE.md`).

### 2. Private ONNX Runtime library

- **Linux (`x86_64`, `aarch64`) and macOS (`arm64`):** Acquired from the pinned
  CPU-only ONNX Runtime 1.31.0 wheels in `recipe.toml`. Corresponding source:
  [ONNX Runtime 1.31.0 source](https://github.com/microsoft/onnxruntime/tree/402979ac1bef89dcd55add41eaa7277c407599eb).
  Its internal Eigen revision `1d8b82b0740839c0de7f1242a3585e3390ff5f33`
  (pinned `eigen-mirror` zip
  `https://github.com/eigen-mirror/eigen/archive/1d8b82b0740839c0de7f1242a3585e3390ff5f33/eigen-1d8b82b0740839c0de7f1242a3585e3390ff5f33.zip`,
  SHA-256 `6a60d76351f97132669daeeb721d6bf14b008101883ad2d687a3201c5c461eb0`)
  remains governed by MPL-2.0; under MPL-2.0 §3.2, its unmodified Source Code
  Form is available at
  [Eigen 1d8b82b0 source](https://gitlab.com/libeigen/eigen/-/tree/1d8b82b0740839c0de7f1242a3585e3390ff5f33).
- **Windows (`x86_64`, `aarch64`):** Built offline with outbound network access
  blocked from
  [ONNX Runtime v1.25.0 source](https://github.com/microsoft/onnxruntime/tree/7a71bc575b189cdedea7fa2c0f87389f870bd10e)
  using the pinned dependency mirror and `protoc` in
  `core/distribution/onnx-windows-inputs.toml`, pinned CMake and Python in
  `core/distribution/builder-inputs.toml`, the reference build controls
  in `core/distribution/onnx-windows-build.ps1` (x64) and
  `core/distribution/onnx-windows-arm64-build.ps1` (ARM64), and the Windows
  build driver at
  `core/speech-worker-helper/scripts/build_windows_ort_and_helper.ps1` (which
  pre-fetches Rust targets and locked crates, then blocks outbound network
  access via Windows Firewall for the ORT, `sherpa-onnx`, and
  `cargo build --locked --offline` builds). Pass and verify in
  `CMakeCache.txt`: `onnxruntime_BUILD_SHARED_LIB=ON`,
  `onnxruntime_REDUCED_OPS_BUILD=ON`, `onnxruntime_DISABLE_CONTRIB_OPS=ON`,
  `onnxruntime_DISABLE_ML_OPS=ON`, `onnxruntime_USE_TELEMETRY=OFF`,
  `CMAKE_MSVC_RUNTIME_LIBRARY=MultiThreadedDLL`, and accelerator providers OFF
  (`CUDA`, `TENSORRT`, `DML`, `ROCM`, `OPENVINO`, `XNNPACK`). Build with the
  Indic speech 37-operator config at
  `core/speech-worker-helper/indic-required-operators.config` (SHA-256
  `aaa4b6adda4024601dba63510716d563a60e3a9c683403d18adea09065354b9f`), which is
  distinct from the baseline face/VAD config at
  `core/distribution/onnx-windows-required-operators.config` (SHA-256
  `1c6d45634ec2c34235c74a99af8f1d4cadfe9fe691e42ca10cf0ad47fde44e72`).
  Its internal Eigen revision `1d8b82b0740839c0de7f1242a3585e3390ff5f33`
  (pinned `eigen-mirror` zip
  `https://github.com/eigen-mirror/eigen/archive/1d8b82b0740839c0de7f1242a3585e3390ff5f33/eigen-1d8b82b0740839c0de7f1242a3585e3390ff5f33.zip`,
  SHA-256 `6a60d76351f97132669daeeb721d6bf14b008101883ad2d687a3201c5c461eb0`)
  remains governed by MPL-2.0; under MPL-2.0 §3.2, its unmodified Source Code
  Form is available at
  [Eigen 1d8b82b0 source](https://gitlab.com/libeigen/eigen/-/tree/1d8b82b0740839c0de7f1242a3585e3390ff5f33).
  On `windows-aarch64`, apply
  `core/distribution/patches/onnxruntime-arm64-fp16-activation.patch` (SHA-256
  `453619afbf05d9005a582ce987f82883c89968a2092cbfa4fc86e08c07f241f8`), pass and
  verify `onnxruntime_USE_KLEIDIAI=ON` and `onnxruntime_USE_QMX_KLEIDIAI_COEXIST=OFF`,
  and seed Arm KleidiAI v1.20.0 from
  `https://github.com/ARM-software/kleidiai/archive/refs/tags/v1.20.0.tar.gz`
  (SHA-256 `e4b84c369f0f39af1660ac71c30f74038d4b89e1f20dde070bb96398382a111f`,
  Apache-2.0, shipped verbatim in `KLEIDIAI-LICENSE.txt`).

### 3. Build the worker binary

```sh
SOLSTONE_SHERPA_SOURCE_DIR=<path/to/sherpa-onnx-2.0.3> \
SOLSTONE_SHERPA_BUILD_DIR=<path/to/sherpa-build> \
SOLSTONE_ORT_INCLUDE_DIR=<path/to/ort-include> \
cargo build --manifest-path core/speech-worker-helper/Cargo.toml \
  --features native-sherpa --release --locked --bin solstone-speech-worker
```

Linux builds use Zig 0.16.0 (`zig cc` / `zig c++`) targeting `glibc 2.28` with
`SOLSTONE_SPEECH_ZIG_CPP=1` so the worker links static LLVM `libc++`,
`libc++abi`, and `libunwind` (noticed in `LINUX-TOOLCHAIN-NOTICES.txt`) and
never requires host `libstdc++` or glibc newer than `2.28`. macOS `arm64` builds
target `MACOSX_DEPLOYMENT_TARGET=15.0` and dynamically link Apple system
`libc++.1.dylib` and `Foundation`.

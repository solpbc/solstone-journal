<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# Speech worker helper source and build directions

The optional native speech worker is the standalone Cargo workspace in this
directory. Its preferred source form is the checked-in Rust and C++ shim source,
`Cargo.toml`, `Cargo.lock`, and `recipe.toml`. Build this helper with its own
manifest and lockfile; do not add its native C++ build edges to `core/Cargo.toml`.

## Default offline protocol check (no native C++ inputs required)

```sh
cargo test --manifest-path core/speech-worker-helper/Cargo.toml --no-default-features --locked --offline
```

When compiled without `--features native-sherpa`, the binary intentionally fails
closed with `ErrorCode::RuntimeLoadFailed` on `OpenRequest` rather than touching
any ambient ONNX Runtime library.

## Native component build (`--features native-sherpa`)

All upstream source archives, versions, and SHA-256 digests are pinned in
`recipe.toml`.

### 1. `sherpa-onnx` v2.0.3 static CPU build (offline, zero FetchContent network access)

Configure `sherpa-onnx` v2.0.3 with `-DSHERPA_ONNX_ENABLE_C_API=ON`,
`-DSHERPA_ONNX_ENABLE_BINARY=OFF`, `-DSHERPA_ONNX_ENABLE_TESTS=OFF`,
`-DSHERPA_ONNX_ENABLE_PORTAUDIO=OFF`, `-DSHERPA_ONNX_ENABLE_WEBSOCKET=OFF`,
`-DSHERPA_ONNX_ENABLE_TTS=OFF`, `-DSHERPA_ONNX_ENABLE_SPEAKER_DIARIZATION=OFF`,
`-DSHERPA_ONNX_ENABLE_GPU=OFF`, `-DSHERPA_ONNX_ENABLE_DIRECTML=OFF`,
`-DSHERPA_ONNX_ENABLE_COREML=OFF`, `-DBUILD_SHARED_LIBS=OFF`, and
`-DORT_API_MANUAL_INIT=1` via compiler definitions, seeding all FetchContent
archives from `recipe.toml` via `FETCHCONTENT_FULLY_DISCONNECTED=ON`.

Two upstream CMake details apply to offline builds:

1. **Eigen 5.0.1 (MPL-2.0):** `kaldi-native-fbank` v1.23.1 (`CMakeLists.txt`)
   and `kaldi-decoder` v0.4.0 (`CMakeLists.txt`) both invoke `include(eigen)`,
   which pulls `eigen` 5.0.1 from `https://gitlab.com/libeigen/eigen/-/archive/5.0.1/eigen-5.0.1.tar.gz`
   (SHA-256 `e9c326dc8c05cd1e044c71f30f1b2e34a6161a3b6ecf445d56b53ff1669e3dec`).
   Under MPL-2.0 §3.2, the corresponding unmodified Eigen 5.0.1 source archive
   is available at [Eigen 5.0.1 source](https://gitlab.com/libeigen/eigen/-/tree/5.0.1).
2. **Windows MSVC `/MD` alignment:** Pass `-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreadedDLL`,
   `-DPython3_EXECUTABLE=<python>`, and `-Dlocation_onnxruntime_lib2=<path/to/onnxruntime.lib>`,
   and align `kaldi-hmm-gmm` v1.2.1 `CMakeLists.txt` from `/MT` to `/MD` so all
   static archives link consistently against the app-local MSVC 143 runtime DLLs
   (`vcruntime140.dll`, `vcruntime140_1.dll` on x64, `msvcp140.dll`, `msvcp140_1.dll`).

### 2. Private ONNX Runtime library

- **Linux (`x86_64`, `aarch64`) and macOS (`arm64`):** Acquired from the pinned
  CPU-only ONNX Runtime 1.31.0 wheels in `recipe.toml`. Corresponding source:
  [ONNX Runtime source](https://github.com/microsoft/onnxruntime/tree/402979ac1bef89dcd55add41eaa7277c407599eb)
  and its internal [Eigen source](https://gitlab.com/libeigen/eigen/-/tree/1d8b82b0740839c0de7f1242a3585e3390ff5f33).
- **Windows (`x86_64`, `aarch64`):** Built offline from
  [ONNX Runtime v1.25.0 source](https://github.com/microsoft/onnxruntime/tree/7a71bc575b189cdedea7fa2c0f87389f870bd10e)
  with telemetry disabled (`--cmake_extra_defines onnxruntime_ENABLE_TELEMETRY=OFF`),
  `--disable_contrib_ops`, `--disable_ml_ops`, reduced operator config
  (SHA-256 `1cabc5d4d09199ac9bb9c8ab541da0faaf98929f071411a6a1f1229a8dd4fd52`),
  and on `windows-aarch64` KleidiAI v1.20.0 (`Apache-2.0`, `KLEIDIAI-LICENSE.txt`).

### 3. Build the worker binary

```sh
SOLSTONE_SHERPA_SOURCE_DIR=<path/to/sherpa-onnx-2.0.3> \
SOLSTONE_SHERPA_BUILD_DIR=<path/to/sherpa-build> \
SOLSTONE_ORT_INCLUDE_DIR=<path/to/ort-include> \
cargo build --manifest-path core/speech-worker-helper/Cargo.toml \
  --features native-sherpa --release --locked --bin solstone-speech-worker
```

Linux builds use `zig cc` / `zig c++` targeting `glibc 2.28` with
`SOLSTONE_SPEECH_ZIG_CPP=1` so the worker links static `libc++` and never
requires host `libstdc++` or glibc newer than `2.28`.

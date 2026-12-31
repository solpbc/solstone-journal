<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# Building speech-worker-v4

Source commit: UNSTAMPED

Check out [solstone-journal](https://github.com/solpbc/solstone-journal) at the commit above. The standalone Cargo workspace in `core/speech-worker-helper` contains the worker, C++ shim, alignment code, patches, build scripts and lockfile. It uses `core/crates/solstone-core-speech-wire` and the workspace metadata in `core/Cargo.toml`. The archive's `recipe.toml` is a copy of `recipe-v4.toml` in the helper directory. Verify downloads against its SHA-256 digests.

Run the protocol tests from the repository root with Rust 1.97.1.

```sh
cargo test --manifest-path core/speech-worker-helper/Cargo.toml --locked
```

## Native libraries

Use [sherpa-onnx at e08581f0079f56b6579d33e36ee4bc92c78fce8f](https://github.com/k2-fsa/sherpa-onnx/tree/e08581f0079f56b6579d33e36ee4bc92c78fce8f). Extract it outside any Git checkout. Inside one, `git apply` silently changes nothing. Apply two patches in this order from the root of the extracted tree.

```sh
git apply --unidiff-zero /absolute/path/to/core/speech-worker-helper/patches/cohere-word-times.patch
git apply /absolute/path/to/core/speech-worker-helper/patches/ort-session-options.patch
```

The first exposes the encoder's timing outputs and stops repeated or incomplete decoding. The second lets the worker set ONNX Runtime CPU session options. The worker does not compile without it. The worker uses sherpa's unmodified [Eigen 5.0.1](https://github.com/eigen-mirror/eigen/tree/bc3b39870ecb690a623a3f49149a358b95c5781d) under MPL-2.0.

On **Windows x64 and ARM64**, use `core/speech-worker-helper/scripts/build_windows_ort_and_helper.ps1` with `-ComponentVersion v4` and the five root paths listed in the script. Prepare the source and dependency archives with `solstone-distribution onnx-windows source-archive` and `solstone-distribution onnx-windows mirror-archive`. The script applies both sherpa patches itself. It checks the inputs against the pinned digests, downloads Rust targets and crates, then blocks outbound build traffic. It builds [ONNX Runtime 1.25.0](https://github.com/microsoft/onnxruntime/tree/7a71bc575b189cdedea7fa2c0f87389f870bd10e) with `onnxruntime_USE_TELEMETRY=OFF`, the 59 operators in `speech-v3-required-operators.config`, and the ARM64 patch in `core/distribution/patches/onnxruntime-arm64-fp16-activation.patch` on ARM64. See `core/distribution/onnx-windows-inputs.toml` for the dependency mirror and `core/distribution/builder-inputs.toml` for the tools. The runtime uses [Eigen 1d8b82b0](https://github.com/eigen-mirror/eigen/tree/1d8b82b0740839c0de7f1242a3585e3390ff5f33) under MPL-2.0. Ship the original Microsoft Visual C++ 14.44.35112 DLLs listed in the recipe unchanged.

On **Linux x64, Linux ARM64 and Apple silicon**, extract the CPU library, LICENSE and ThirdPartyNotices.txt from the Microsoft wheel listed in the recipe. Use the headers from [ONNX Runtime 1.32.0](https://github.com/microsoft/onnxruntime/tree/fab30a46491a40f5e4c968b80e8a59acbbb91b53). Its MPL-2.0 Eigen source consists of [revision bc3b3987](https://github.com/eigen-mirror/eigen/tree/bc3b39870ecb690a623a3f49149a358b95c5781d) with the [s390x build patch](https://github.com/microsoft/onnxruntime/blob/fab30a46491a40f5e4c968b80e8a59acbbb91b53/cmake/patches/eigen/s390x-build-werror.patch) and [SSE2 comparison patch](https://github.com/microsoft/onnxruntime/blob/fab30a46491a40f5e4c968b80e8a59acbbb91b53/cmake/patches/eigen/sse2-pcmp-lt-int64-sign.patch).

## Linux and macOS build

Set `SOLSTONE_SHERPA_SOURCE_DIR` to the patched source tree, `SOLSTONE_SHERPA_BUILD_DIR` to a new build directory containing the dependency archives from the recipe and `SOLSTONE_ORT_INCLUDE_DIR` to the runtime headers. Export `SHERPA_ONNXRUNTIME_INCLUDE_DIR` with the same header path and `SHERPA_ONNXRUNTIME_LIB_DIR` with the library directory. Provide the unversioned library name there as a symlink for CMake.

Use Zig 0.16.0 as the C and C++ compiler and linker on Linux, targeting glibc 2.28. Export `SOLSTONE_SPEECH_ZIG_CPP=1` to link LLVM libc++, libc++abi and libunwind statically. On macOS use Apple Clang with `MACOSX_DEPLOYMENT_TARGET=15.0` and add `-DSHERPA_ONNX_DISABLE_COREML` to the C++ flags.

```sh
cmake -S "$SOLSTONE_SHERPA_SOURCE_DIR" -B "$SOLSTONE_SHERPA_BUILD_DIR" \
  -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF \
  -DCMAKE_CXX_FLAGS="$CXXFLAGS -DORT_API_MANUAL_INIT" \
  -DSHERPA_ONNX_USE_PRE_INSTALLED_ONNXRUNTIME_IF_AVAILABLE=ON \
  -DSHERPA_ONNX_ENABLE_C_API=ON -DSHERPA_ONNX_BUILD_C_API_EXAMPLES=OFF \
  -DSHERPA_ONNX_ENABLE_BINARY=OFF -DSHERPA_ONNX_ENABLE_TESTS=OFF \
  -DSHERPA_ONNX_ENABLE_PORTAUDIO=OFF -DSHERPA_ONNX_ENABLE_WEBSOCKET=OFF \
  -DSHERPA_ONNX_ENABLE_TTS=OFF -DSHERPA_ONNX_ENABLE_SPEAKER_DIARIZATION=OFF \
  -DSHERPA_ONNX_ENABLE_GPU=OFF -DSHERPA_ONNX_ENABLE_DIRECTML=OFF \
  -DSHERPA_ONNX_LINK_LIBSTDCPP_STATICALLY=OFF
cmake --build "$SOLSTONE_SHERPA_BUILD_DIR" --target sherpa-onnx-c-api
cargo build --manifest-path core/speech-worker-helper/Cargo.toml \
  --features native-cohere --release --locked --bin solstone-speech-worker
```

Place the versioned private runtime beside the worker. The worker sets `ORT_DISABLE_TELEMETRY=1` before loading it.

## Options and results

The process that starts the worker can set two optional fields in `OpenRequest`, defined in `core/crates/solstone-core-speech-wire/src/protocol.rs`.

- `memory_profile` is `balanced` or `low_ram`. Both turn off memory pattern planning and thread spinning. `low_ram` also turns off the CPU memory arena and weight prepacking. When the field is absent, the worker chooses `low_ram` on machines with 8 GiB of memory or less and `balanced` otherwise.
- `language_tag` sets the prompt language, such as `en`, for Cohere models only. The tag must be listed in `COHERE_LANGUAGE_TAGS` and have a matching token in the model's `tokens.txt`. When the field is absent, the worker uses `ko`.

When the Cohere decoder returns no text for a stretch of audio on purpose, the result's `suppression` field gives the reason: `silence`, `runaway` for repeated output or `max_tokens` for output that reached the token limit.

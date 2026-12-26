<!-- SPDX-License-Identifier: AGPL-3.0-only -->

# Screen OCR source and build directions

The helper is the standalone Cargo workspace in this directory. Its preferred
source form is the checked-in Rust source, `Cargo.toml`, and `Cargo.lock`.
Build the helper with its own manifest and lock; do not add its dependency graph
to `core/Cargo.toml`.

OAR OCR source is pinned in `recipe.toml` to
`https://github.com/GreatV/oar-ocr` revision
`84817f58d7a0932d5368a9fa18105ba5d842af29`.

The helper uses ONNX Runtime 1.31.0. Linux and macOS use the wheels pinned
in `recipe.toml`. All platforms use the source at
`https://github.com/microsoft/onnxruntime` revision
`402979ac1bef89dcd55add41eaa7277c407599eb`. The Eigen source revision used by
that build is `1d8b82b0740839c0de7f1242a3585e3390ff5f33` from
`https://gitlab.com/libeigen/eigen`. The runtime archive is kept intact in the
acquisition cache for provenance. Staging extracts the native runtime and
its shared-provider dependency when present, plus that archive's `LICENSE` and
`ThirdPartyNotices.txt`.

### Windows runtime

We build both Windows libraries with telemetry disabled. From the ONNX
Runtime revision above, use Visual Studio 2022 with the x64 and ARM64 C++
tools, CMake 3.31.12, Python 3.12.10 and the Windows x64 protoc 33.6
listed in `cmake/deps.txt`. Make the FlatBuffers 23.5.26 Python package
available to that interpreter. In PowerShell, with those tools on PATH, run

```powershell
foreach ($target in 'x64', 'arm64') {
    $arch = @()
    if ($target -eq 'arm64') { $arch += '--arm64' }
    python tools/ci_build/build.py --build_dir "C:\$target" --config Release `
        --update --build --skip_tests --skip_submodule_sync --parallel 12 `
        --build_shared_lib --no_telemetry --compile_no_warning_as_error `
        --path_to_protoc_exe (Get-Command protoc.exe).Source `
        --cmake_generator 'Visual Studio 17 2022' @arch `
        --cmake_extra_defines onnxruntime_BUILD_UNIT_TESTS=OFF `
        "Python3_EXECUTABLE=$((Get-Command python.exe).Source)" `
        CMAKE_MSVC_RUNTIME_LIBRARY=MultiThreadedDLL
    if ($LASTEXITCODE) { throw "Build failed for $target" }
}
```

For each target, put `onnxruntime.dll` and `onnxruntime_providers_shared.dll`
from the Release output under `onnxruntime/capi/` in a ZIP file. Include the
source tree's `LICENSE` and `ThirdPartyNotices.txt` under `onnxruntime/`.
The Windows entries in `recipe.toml` pin the local archives by name and
SHA-256. For your own build, put the archives in the journal repository
under `target/catalog-input-cache/screen-ocr/windows-x86_64/` and
`target/catalog-input-cache/screen-ocr/windows-aarch64/`, respectively.
Update those pins and run `make screen-ocr-rust-notices` before staging.

### Models

Detector, recognizer, and dictionary source revisions, exact URLs, hashes,
dictionary materialization, CPU settings, and framing limits are pinned in
`recipe.toml`. Desktop builds also stage the in-repo OCR line-script classifier
at `models/script_classifier.onnx`, whose training and generation code, source
manifest, model card, and license live in `script-classifier/`. The helper
source and classifier scripts (`script-classifier/generate.py` and
`script-classifier/train.py`) are AGPL-3.0-only. OAR, the PP-OCR model and
dictionary, and the line-script classifier weights (`models/script_classifier.onnx`),
model card, and source manifest retain their separate Apache-2.0 notices and
attribution in `NOTICE`, `LICENSE-APACHE`, `script-classifier/NOTICE`, and
`script-classifier/LICENSE`.

For a native host build, from the repository root:

```sh
cargo build --manifest-path core/screen-ocr-helper/Cargo.toml --release --locked
```

Main-workspace builds continue to use their existing
ONNX Runtime dependency; the helper does not upgrade it.

The pinned runtime's corresponding source includes its build scripts and
instructions at [ONNX Runtime source](https://github.com/microsoft/onnxruntime/tree/402979ac1bef89dcd55add41eaa7277c407599eb).
The exact Eigen source is available at [Eigen source](https://gitlab.com/libeigen/eigen/-/tree/1d8b82b0740839c0de7f1242a3585e3390ff5f33).
Runtime dependency notices are shipped in full, and Rust dependency versions,
checksums, source locations and notices are tracked in
`core/distribution/screen-ocr-rust-sources.json` and
`core/distribution/screen-ocr-rust-NOTICES.txt` (shipped in the staged bundle
as `provenance/rust-sources.json` and `licenses/rust-NOTICES.txt`).

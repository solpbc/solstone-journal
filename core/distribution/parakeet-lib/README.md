# Controlled Linux `libparakeet.so` Build

This directory builds the Linux `libparakeet.so` shared library (`cpu` and `vulkan` backends, `x86_64` and `aarch64`) offline inside a glibc 2.34 / GCC 11 container so packaged builds meet the repository's ELF floor without importing newer `GLIBC` or `GLIBCXX` symbol versions.

## Inputs

- `mudler/parakeet.cpp` `v0.6.1` (`5c9b0fbbd8e611d88e47d7e1ebae9bca9b447e8f`, SHA-256 `a6544898a6721a9ab54a8af37362cb9a79a8b50feaf16a597091790a8874debe`)
- `ggml-org/ggml` (`e705c5fed490514458bdd2eaddc43bd098fcce9b`, SHA-256 `77eacb7cc20c2e47ffbaa5a69fe6f9fd9da0bea2a6431b7fae1a8283cb2c4e43`)
- Upstream `third_party/ggml-patches/0001..0004` applied inside `third_party/ggml`
- Sequential patches applied with `patch --batch --forward --fuzz=0 -p1`:
  1. `../mobile/parakeet-thread-budget.patch` (adds `parakeet_capi_set_threads` and `parakeet_capi_get_threads`)
  2. `../mobile/parakeet-graph-failure.patch` (turns failed graph compute into a C++ exception instead of returning stale output)
  3. `../mobile/parakeet-weight-failure.patch` (turns failed weight realization into a C++ exception)
  4. `../parakeet-patches/parakeet-lifecycle-capi.patch` (adds `parakeet_capi_shutdown_backend` and `parakeet_capi_backend_device`)
  5. `../parakeet-patches/parakeet-mel-window-uaf.patch` (reads the Hann window tensor length before freeing the host context; upstream commit `8a271543bf717aa3217a51321d924dd9ff2c4a47`)

## Architecture Baselines

- `x86_64`: explicitly pins `GGML_NATIVE=OFF` with `GGML_SSE42=ON`, `GGML_AVX=ON`, `GGML_AVX2=ON`, `GGML_BMI2=ON`, `GGML_FMA=ON`, `GGML_F16C=ON`, `GGML_AVX512=OFF`, and `GGML_AVX_VNNI=OFF`, matching the SIMD set of the upstream `v0.6.1` Linux release build regardless of `SOURCE_DATE_EPOCH`.
- `aarch64`: pins `GGML_NATIVE=OFF` and `GGML_CPU_ARM_ARCH=armv8-a`. `src/ternary_kernels_neon.cpp` compiles dotprod kernels guarded by runtime `getauxval(AT_HWCAP) & HWCAP_ASIMDDP`; `build.py` disassembles every compiled `.o` file to confirm `sdot`/`udot` appear only in `ternary_kernels_neon.cpp.o` and that it carries no `.init_array` or `.ctors` section.
- Both architectures disable `PARAKEET_WITH_CED`, `PARAKEET_WITH_VOICEDETECT`, `PARAKEET_BUILD_CLI`, `PARAKEET_BUILD_SERVER`, and `PARAKEET_BUILD_TESTS`, strip debug sections (`--strip-unneeded`), remap the scratch build root to `/build` via `-ffile-prefix-map` and `-fdebug-prefix-map`, and omit ELF build IDs (`-Wl,--build-id=none`).

## Usage

Build the AlmaLinux 9 toolchain image with a digest-pinned base for the host architecture, then run `build.py` with networking disabled:

```sh
# x86_64 base digest: sha256:1a53e1f464e0c45e33fa151792506425d07daed052ede38b106a3926f1a73019
# aarch64 base digest: sha256:02df05719ef287ebd0df0a1eedb9172a00bd70703aed7b25660e426b8e0d6047
podman build -f Dockerfile.almalinux9 \
  --build-arg BASE_IMAGE=docker.io/library/almalinux@<digest> \
  -t localhost/parakeet-lib-builder:alma9 .

podman run --rm --network=none \
  -v /path/to/core/distribution:/dist:ro \
  -v /path/to/sources:/src:ro \
  -v /path/to/out:/out:rw \
  localhost/parakeet-lib-builder:alma9 \
  python3 /dist/parakeet-lib/build.py \
    --parakeet-source /src/parakeet-5c9b0fbbd8e6.tar.gz \
    --ggml-source /src/ggml-e705c5fed490.tar.gz \
    --out /out
```

Each output tarball (`parakeet-v0.6.1-sol1-lib-linux-<backend>-<arch>.tar.gz`, where `<arch>` is `x64` or `arm64`) contains `libparakeet.so`, `LICENSE`, `ggml-LICENSE`, `llamafile-LICENSE.txt`, `YaRN-LICENSE.txt`, `include/parakeet.h`, and `include/parakeet_capi.h` under a matching top-level directory (`parakeet-v0.6.1-sol1-lib-linux-<backend>-<arch>/`). `build.py` also writes `receipt-<arch>.json` with input digests, the 10 queried toolchain RPM versions, CMake cache hashes, and ELF check results.

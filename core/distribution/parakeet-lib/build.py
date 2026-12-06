#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Build controlled Linux libparakeet.so (CPU and/or Vulkan) offline.

Run inside a glibc 2.34 / GCC 11 container (see Dockerfile.almalinux9) with
`--network=none` over SHA-256-verified upstream source tarballs. Patches are
applied strictly in order with `patch --batch --forward --fuzz=0 -p1`, SIMD
CMake options are pinned explicitly so `SOURCE_DATE_EPOCH` cannot flip defaults,
and every built shared object is checked against the exact per-architecture ELF
floor, exported ABI v10 symbol list, negative symbol census, and path-leak guard.
"""

import argparse
import gzip
import hashlib
import io
import json
import os
import platform
import re
import shutil
import subprocess
import tarfile
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
DIST_DIR = HERE.parent
MOBILE_DIR = DIST_DIR / "mobile"
PATCHES_DIR = DIST_DIR / "parakeet-patches"
LICENSES_DIR = DIST_DIR / "licenses" / "parakeet"

CATALOG_VERSION = "v0.6.1-sol1"
CMAKE_VERSION = "0.6.1"
PARAKEET_COMMIT = "5c9b0fbbd8e611d88e47d7e1ebae9bca9b447e8f"
PARAKEET_TARBALL_SHA256 = "a6544898a6721a9ab54a8af37362cb9a79a8b50feaf16a597091790a8874debe"
GGML_COMMIT = "e705c5fed490514458bdd2eaddc43bd098fcce9b"
GGML_TARBALL_SHA256 = "77eacb7cc20c2e47ffbaa5a69fe6f9fd9da0bea2a6431b7fae1a8283cb2c4e43"

GGML_PATCHES = [
    (
        "0001-ggml-cpu-fold-broadcast-iterations-in-llamafile_sgem.patch",
        "779bb7c37d38c7a007e9f6e874db7040fafe7e9d93d4152efcbdae8fa560963b",
    ),
    (
        "0002-metal-conv-2d-dw.patch",
        "55bad8241fd355fbecb63516a5778dd92b916fdd97b6e780ff2979b74f4a8fe3",
    ),
    (
        "0003-metal-pad-leading.patch",
        "61e7e7be0a2b22afa8aa05afb1d90d89e75f67a2ecdc0fa7d8f51bd705002609",
    ),
    (
        "0004-cuda-pad-grid-stride.patch",
        "6a57d875c16a0f9aee42f88b9f07ba44fdf05718f54009697299495d8fb02424",
    ),
]

# Load-bearing sequential order:
# 1. thread-budget shifts src/ggml_graph.cpp (+12 lines) and adds headers to src/parakeet_capi.cpp.
# 2. graph-failure expects thread-budget's line offsets in src/ggml_graph.cpp.
# 3. weight-failure guards backend realize_weights failures.
# 4. lifecycle-capi appends beside thread-budget's declarations in parakeet_capi.{h,cpp}.
# 5. mel-window-uaf reorders two lines in src/mel.cpp.
PARAKEET_PATCH_PATHS = [
    MOBILE_DIR / "parakeet-thread-budget.patch",
    MOBILE_DIR / "parakeet-graph-failure.patch",
    MOBILE_DIR / "parakeet-weight-failure.patch",
    PATCHES_DIR / "parakeet-lifecycle-capi.patch",
    PATCHES_DIR / "parakeet-mel-window-uaf.patch",
]

REQUIRED_EXPORTS = (
    "parakeet_capi_abi_version",
    "parakeet_version",
    "parakeet_capi_load",
    "parakeet_capi_load_error",
    "parakeet_capi_free",
    "parakeet_capi_transcribe_pcm_batch_json",
    "parakeet_capi_last_error",
    "parakeet_capi_free_string",
    "parakeet_capi_set_threads",
    "parakeet_capi_get_threads",
    "parakeet_capi_shutdown_backend",
    "parakeet_capi_backend_device",
)

FORBIDDEN_SYMBOL_PREFIXES = ("httplib::", "ced::", "vd::")
FORBIDDEN_DYNAMIC_TAGS = ("RPATH", "RUNPATH", "AUDIT", "DEPAUDIT", "FILTER", "AUXILIARY")

GLIBC_CEILING = (2, 34)

_COMMON_CXXABI = {
    "CXXABI_1.3",
    *(f"CXXABI_1.3.{i}" for i in range(1, 14)),
    "CXXABI_TM_1",
}
_COMMON_GLIBCXX = {
    "GLIBCXX_3.4",
    *(f"GLIBCXX_3.4.{i}" for i in range(1, 30)),
}
_COMMON_LIBGOMP = {
    "GOACC_2.0",
    "GOACC_2.0.1",
    "GOMP_1.0",
    "GOMP_2.0",
    "GOMP_3.0",
    "GOMP_4.0",
    "GOMP_4.0.1",
    "GOMP_4.5",
    "GOMP_5.0",
    "GOMP_5.0.1",
    "GOMP_PLUGIN_1.0",
    "GOMP_PLUGIN_1.1",
    "GOMP_PLUGIN_1.2",
    "GOMP_PLUGIN_1.3",
    "OACC_2.0",
    "OACC_2.0.1",
    "OACC_2.5",
    "OACC_2.5.1",
    "OACC_2.6",
    "OMP_1.0",
    "OMP_2.0",
    "OMP_3.0",
    "OMP_3.1",
    "OMP_4.0",
    "OMP_4.5",
    "OMP_5.0",
    "OMP_5.0.1",
}

ARCH_POLICY = {
    "x64": {
        "machine": "Advanced Micro Devices X86-64",
        "loader": "ld-linux-x86-64.so.2",
        "libstdcxx": _COMMON_CXXABI | _COMMON_GLIBCXX | {"CXXABI_FLOAT128"},
        "libgcc": {
            "GCC_3.0",
            "GCC_3.3",
            "GCC_3.3.1",
            "GCC_3.4",
            "GCC_3.4.2",
            "GCC_3.4.4",
            "GCC_4.0.0",
            "GCC_4.2.0",
            "GCC_4.3.0",
            "GCC_4.7.0",
            "GCC_4.8.0",
            "GCC_7.0.0",
        },
        "libgomp": _COMMON_LIBGOMP,
    },
    "arm64": {
        "machine": "AArch64",
        "loader": "ld-linux-aarch64.so.1",
        "libstdcxx": _COMMON_CXXABI | _COMMON_GLIBCXX,
        "libgcc": {
            "GCC_11.0",
            "GCC_3.0",
            "GCC_3.3",
            "GCC_3.3.1",
            "GCC_3.4",
            "GCC_3.4.2",
            "GCC_3.4.4",
            "GCC_4.0.0",
            "GCC_4.2.0",
            "GCC_4.3.0",
            "GCC_4.5.0",
            "GCC_4.7.0",
            "GCC_7.0.0",
            "GLIBC_2.0",
        },
        "libgomp": _COMMON_LIBGOMP,
    },
}

# Allowed core Vulkan loader imports present since Vulkan 1.0/1.1 (well below
# Ubuntu 22.04 1.3.204 and Debian 12 1.3.239); ggml-vulkan dispatches extensions
# dynamically via vkGetInstanceProcAddr.
ALLOWED_VULKAN_IMPORTS = {
    "vkGetInstanceProcAddr",
    "vkGetDeviceProcAddr",
    "vkCreateInstance",
    "vkEnumerateInstanceExtensionProperties",
    "vkEnumerateInstanceLayerProperties",
    "vkEnumerateInstanceVersion",
    "vkCmdCopyBuffer",
    "vkGetPhysicalDeviceFeatures2",
}


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def verify_sha256(path: Path, expected: str, label: str) -> None:
    actual = sha256_file(path)
    if actual != expected:
        raise SystemExit(f"{label} ({path}): sha256 {actual} != expected {expected}")


def run(cmd: list[str], **kwargs) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, check=True, **kwargs)


def capture(cmd: list[str]) -> str:
    return subprocess.run(cmd, check=True, capture_output=True, text=True).stdout


def host_arch_label() -> str:
    m = platform.machine()
    if m == "x86_64":
        return "x64"
    if m in ("aarch64", "arm64"):
        return "arm64"
    raise SystemExit(f"unsupported host architecture: {m}")


def extract_strip_top(archive: Path, dest: Path) -> None:
    dest.mkdir(parents=True, exist_ok=True)
    with tarfile.open(archive, "r:gz") as tf:
        members = tf.getmembers()
        if not members:
            raise SystemExit(f"empty tarball: {archive}")
        for member in members:
            parts = Path(member.name).parts
            if len(parts) <= 1:
                continue
            rel = Path(*parts[1:])
            if rel.is_absolute() or ".." in rel.parts:
                raise SystemExit(f"unsafe tarball member path: {member.name}")
            if member.issym() or member.islnk():
                raise SystemExit(f"refusing link in source tarball: {member.name}")
            target = dest / rel
            if member.isdir():
                target.mkdir(parents=True, exist_ok=True)
            elif member.isfile():
                target.parent.mkdir(parents=True, exist_ok=True)
                src = tf.extractfile(member)
                assert src is not None
                with target.open("wb") as out:
                    shutil.copyfileobj(src, out)
                os.chmod(target, 0o755 if (member.mode & 0o111) else 0o644)


def assert_cmake_cache(cache_path: Path, expected: dict[str, str]) -> None:
    text = cache_path.read_text(encoding="utf-8")
    for key, want in expected.items():
        pattern = rf"^{re.escape(key)}(?::[A-Z_]+)?={re.escape(want)}$"
        if not re.search(pattern, text, flags=re.MULTILINE):
            actual = [line for line in text.splitlines() if line.startswith(f"{key}:") or line.startswith(f"{key}=")]
            raise SystemExit(f"CMakeCache mismatch for {key}={want}; found: {actual}")


def parse_glibc_version(tag: str) -> tuple[int, ...]:
    body = tag.removeprefix("GLIBC_")
    return tuple(int(part) for part in body.split("."))


def inspect_elf(
    unstripped: Path,
    stripped: Path,
    build_dir: Path,
    arch: str,
    backend: str,
    work_root: str,
) -> dict:
    policy = ARCH_POLICY[arch]

    hdr = capture(["readelf", "-hW", str(stripped)])
    if "Type:" not in hdr or "DYN (" not in hdr:
        raise SystemExit(f"{stripped}: expected ET_DYN ELF shared object")
    if policy["machine"] not in hdr:
        raise SystemExit(f"{stripped}: expected machine {policy['machine']}")

    phdrs = capture(["readelf", "-lW", str(stripped)])
    if re.search(r"^\s*INTERP\s+", phdrs, flags=re.MULTILINE):
        raise SystemExit(f"{stripped}: unexpected PT_INTERP on shared library")

    dyn = capture(["readelf", "-dW", str(stripped)])
    sonames = re.findall(r"\(SONAME\)\s+Library soname:\s+\[([^\]]+)\]", dyn)
    if sonames != ["libparakeet.so"]:
        raise SystemExit(f"{stripped}: expected SONAME [libparakeet.so], got {sonames}")
    for tag in FORBIDDEN_DYNAMIC_TAGS:
        if re.search(rf"\({tag}\)", dyn):
            raise SystemExit(f"{stripped}: forbidden dynamic tag ({tag})")

    needed = re.findall(r"\(NEEDED\)\s+Shared library:\s+\[([^\]]+)\]", dyn)
    allowed_needed = {
        "libc.so.6",
        "libm.so.6",
        "libstdc++.so.6",
        "libgcc_s.so.1",
        "libgomp.so.1",
        policy["loader"],
    }
    if backend == "vulkan":
        allowed_needed.add("libvulkan.so.1")
    extra_needed = sorted(set(needed) - allowed_needed)
    if extra_needed:
        raise SystemExit(f"{stripped}: unexpected DT_NEEDED entries: {extra_needed} (all={needed})")
    if backend == "vulkan" and "libvulkan.so.1" not in needed:
        raise SystemExit(f"{stripped}: vulkan build missing DT_NEEDED libvulkan.so.1")
    if backend == "cpu" and "libvulkan.so.1" in needed:
        raise SystemExit(f"{stripped}: cpu build unexpectedly depends on libvulkan.so.1")

    vers = capture(["readelf", "-VW", str(stripped)])
    in_verneed = False
    cur_file = None
    ver_imports: dict[str, set[str]] = {}
    for line in vers.splitlines():
        if line.startswith("Version needs section"):
            in_verneed = True
            continue
        if in_verneed and line.startswith("Version "):
            in_verneed = False
            continue
        if not in_verneed:
            continue
        m_file = re.search(r"File:\s+(\S+)", line)
        if m_file:
            cur_file = m_file.group(1)
            ver_imports.setdefault(cur_file, set())
            continue
        m_name = re.search(r"Name:\s+(\S+)", line)
        if m_name and cur_file:
            ver_imports[cur_file].add(m_name.group(1))

    max_glibc = (0, 0)
    for soname, tags in ver_imports.items():
        for tag in sorted(tags):
            if tag.startswith("GLIBC_PRIVATE") or tag.startswith("GLIBC_ABI_"):
                raise SystemExit(f"{stripped}: forbidden glibc tag {tag} from {soname}")
            if soname in ("libc.so.6", "libm.so.6", policy["loader"]):
                if not tag.startswith("GLIBC_"):
                    raise SystemExit(f"{stripped}: unexpected tag {tag} from {soname}")
                parsed = parse_glibc_version(tag)
                if parsed[:2] > GLIBC_CEILING or (parsed[:2] == GLIBC_CEILING and any(p > 0 for p in parsed[2:])):
                    raise SystemExit(f"{stripped}: {soname} imports {tag} > GLIBC_{GLIBC_CEILING[0]}.{GLIBC_CEILING[1]}")
                if parsed > max_glibc:
                    max_glibc = parsed
            elif soname == "libstdc++.so.6":
                if tag not in policy["libstdcxx"]:
                    raise SystemExit(f"{stripped}: libstdc++.so.6 tag {tag} outside GCC 11 floor for {arch}")
            elif soname == "libgcc_s.so.1":
                if tag not in policy["libgcc"]:
                    raise SystemExit(f"{stripped}: libgcc_s.so.1 tag {tag} outside GCC 11 floor for {arch}")
            elif soname == "libgomp.so.1":
                if tag not in policy["libgomp"]:
                    raise SystemExit(f"{stripped}: libgomp.so.1 tag {tag} outside GCC 11 floor for {arch}")
            elif soname == "libvulkan.so.1":
                raise SystemExit(f"{stripped}: unexpected versioned libvulkan.so.1 tag {tag}")
            else:
                raise SystemExit(f"{stripped}: versioned import from unexpected library {soname}: {tag}")

    # Verify all 12 required ABI v10 C-API exports are defined GLOBAL DEFAULT FUNC.
    dynsyms = capture(["readelf", "--dyn-syms", "-W", str(stripped)])
    exported: set[str] = set()
    vk_undef: list[str] = []
    for line in dynsyms.splitlines():
        cols = line.split()
        if len(cols) < 8 or not cols[0].endswith(":"):
            continue
        sym_type, bind, vis, ndx, name = cols[3], cols[4], cols[5], cols[6], cols[7]
        base_name = name.split("@", 1)[0]
        if ndx != "UND" and sym_type == "FUNC" and bind == "GLOBAL" and vis == "DEFAULT":
            exported.add(base_name)
        if ndx == "UND" and base_name.startswith("vk"):
            vk_undef.append(base_name)
    missing_exports = [sym for sym in REQUIRED_EXPORTS if sym not in exported]
    if missing_exports:
        raise SystemExit(f"{stripped}: missing required C API exports: {missing_exports}")

    if backend == "vulkan":
        unexpected_vk = sorted(set(vk_undef) - ALLOWED_VULKAN_IMPORTS)
        if unexpected_vk:
            raise SystemExit(f"{stripped}: unexpected direct Vulkan loader imports: {unexpected_vk}")
    elif vk_undef:
        raise SystemExit(f"{stripped}: cpu build has Vulkan imports: {vk_undef}")

    # Negative symbol census on both unstripped and stripped libraries.
    for target_path in (unstripped, stripped):
        nm_out = capture(["nm", "-C", "--defined-only", str(target_path)]) if target_path == unstripped else capture(["nm", "-CD", "--defined-only", str(target_path)])
        for prefix in FORBIDDEN_SYMBOL_PREFIXES:
            hits = [ln for ln in nm_out.splitlines() if prefix in ln]
            if hits:
                raise SystemExit(f"{target_path}: forbidden symbol prefix '{prefix}' found ({hits[0]})")

    # Verify no container scratch work root leaks into the stripped binary.
    raw_bytes = stripped.read_bytes()
    if work_root.encode("utf-8") in raw_bytes:
        raise SystemExit(f"{stripped}: scratch build root '{work_root}' leaked into binary bytes")

    # On aarch64, verify every compiled object file contains zero sdot/udot
    # instructions except ternary_kernels_neon.cpp.o (which dispatches behind
    # runtime getauxval(AT_HWCAP) & HWCAP_ASIMDDP and carries no .init_array).
    dotprod_objects: list[str] = []
    if arch == "arm64":
        bad_objs: list[str] = []
        for obj in sorted(build_dir.rglob("*.o")):
            disasm = capture(["objdump", "-d", str(obj)])
            if re.search(r"\b[su]dot\b", disasm):
                rel = obj.relative_to(build_dir).as_posix()
                dotprod_objects.append(rel)
                if obj.name != "ternary_kernels_neon.cpp.o":
                    bad_objs.append(rel)
                else:
                    secs = capture(["readelf", "-SW", str(obj)])
                    if ".init_array" in secs or ".ctors" in secs:
                        raise SystemExit(f"{rel}: unexpected static constructor section in dotprod object")
        if bad_objs:
            raise SystemExit(
                f"{unstripped}: unguarded aarch64 sdot/udot instructions in non-allowlisted objects: {bad_objs}"
            )

    return {
        "soname": sonames[0],
        "needed": needed,
        "max_glibc": ".".join(str(x) for x in max_glibc),
        "version_imports": {k: sorted(v) for k, v in sorted(ver_imports.items())},
        "required_exports_verified": len(REQUIRED_EXPORTS),
        "vulkan_undef_symbols": sorted(set(vk_undef)),
        "aarch64_dotprod_objects": dotprod_objects,
        "stripped_bytes": stripped.stat().st_size,
        "stripped_sha256": sha256_file(stripped),
    }


def write_deterministic_tar_gz(archive_path: Path, stem: str, entries: list[tuple[str, bytes, int]]) -> None:
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w", format=tarfile.PAX_FORMAT) as tf:
        dirs: set[str] = {stem}
        for rel, _, _ in entries:
            parent = Path(stem) / Path(rel).parent
            while str(parent) != ".":
                dirs.add(parent.as_posix())
                parent = parent.parent
        for d in sorted(dirs):
            info = tarfile.TarInfo(d)
            info.type = tarfile.DIRTYPE
            info.mode = 0o755
            info.mtime = 0
            info.uid = 0
            info.gid = 0
            info.uname = "root"
            info.gname = "root"
            tf.addfile(info)
        for rel, data, mode in sorted(entries, key=lambda item: item[0]):
            info = tarfile.TarInfo(f"{stem}/{rel}")
            info.size = len(data)
            info.mode = mode
            info.mtime = 0
            info.uid = 0
            info.gid = 0
            info.uname = "root"
            info.gname = "root"
            tf.addfile(info, io.BytesIO(data))
    with archive_path.open("wb") as raw:
        with gzip.GzipFile(filename="", mode="wb", fileobj=raw, compresslevel=9, mtime=0) as gz:
            gz.write(buf.getvalue())


def toolchain_versions() -> dict[str, str]:
    info = {
        "gcc": capture(["g++", "--version"]).splitlines()[0].strip(),
        "cmake": capture(["cmake", "--version"]).splitlines()[0].strip(),
        "ld": capture(["ld", "--version"]).splitlines()[0].strip(),
        "ninja": capture(["ninja", "--version"]).strip(),
        "glibc": capture(["ldd", "--version"]).splitlines()[0].strip(),
    }
    if shutil.which("glslc"):
        info["glslc"] = capture(["glslc", "--version"]).splitlines()[0].strip()
    if shutil.which("rpm"):
        pkgs = [
            "glibc",
            "gcc-c++",
            "cmake",
            "ninja-build",
            "glslc",
            "vulkan-headers",
            "vulkan-loader-devel",
            "spirv-headers-devel",
            "binutils",
            "patch",
        ]
        info["rpm_nevras"] = capture(["rpm", "-q", *pkgs]).strip().splitlines()
    return info


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--parakeet-source", required=True, type=Path)
    ap.add_argument("--ggml-source", required=True, type=Path)
    ap.add_argument("--out", required=True, type=Path)
    ap.add_argument("--backend", choices=("cpu", "vulkan", "both"), default="both")
    ap.add_argument("--jobs", type=int, default=os.cpu_count() or 4)
    ap.add_argument("--work-parent", type=Path, default=None)
    args = ap.parse_args()

    arch = host_arch_label()
    parakeet_tgz = args.parakeet_source.resolve()
    ggml_tgz = args.ggml_source.resolve()
    out_dir = args.out.resolve()

    verify_sha256(parakeet_tgz, PARAKEET_TARBALL_SHA256, "parakeet source tarball")
    verify_sha256(ggml_tgz, GGML_TARBALL_SHA256, "ggml source tarball")

    for p in PARAKEET_PATCH_PATHS:
        if not p.is_file():
            raise SystemExit(f"missing required patch: {p}")
    yarn_license = LICENSES_DIR / "YaRN-LICENSE.txt"
    llamafile_license = LICENSES_DIR / "llamafile-LICENSE.txt"
    for lic in (yarn_license, llamafile_license):
        if not lic.is_file():
            raise SystemExit(f"missing required license notice: {lic}")

    out_dir.mkdir(parents=True, exist_ok=True)
    backends = ["cpu", "vulkan"] if args.backend == "both" else [args.backend]

    work_kwargs = {"prefix": "parakeet-lib-build-"}
    if args.work_parent is not None:
        args.work_parent.mkdir(parents=True, exist_ok=True)
        work_kwargs["dir"] = str(args.work_parent.resolve())

    patch_records: list[dict[str, str]] = []
    outputs: dict[str, dict] = {}

    with tempfile.TemporaryDirectory(**work_kwargs) as work_str:
        work = Path(work_str)
        src = work / "src"
        extract_strip_top(parakeet_tgz, src)
        ggml_dir = src / "third_party" / "ggml"
        extract_strip_top(ggml_tgz, ggml_dir)

        for name, expected_sha in GGML_PATCHES:
            patch_file = src / "third_party" / "ggml-patches" / name
            verify_sha256(patch_file, expected_sha, f"ggml patch {name}")
            run(
                ["patch", "--batch", "--forward", "--fuzz=0", "-p1", "-i", str(patch_file)],
                cwd=ggml_dir,
            )
            patch_records.append({"scope": "ggml", "name": name, "sha256": expected_sha})

        for patch_file in PARAKEET_PATCH_PATHS:
            p_sha = sha256_file(patch_file)
            run(
                ["patch", "--batch", "--forward", "--fuzz=0", "-p1", "-i", str(patch_file)],
                cwd=src,
            )
            patch_records.append(
                {
                    "scope": "parakeet",
                    "name": patch_file.relative_to(DIST_DIR).as_posix(),
                    "sha256": p_sha,
                }
            )

        prefix_flags = f"-ffile-prefix-map={work_str}=/build -fdebug-prefix-map={work_str}=/build"
        link_flags = "-Wl,--as-needed -Wl,--build-id=none"

        for backend in backends:
            build_dir = work / f"build-{backend}"
            vk_on = "ON" if backend == "vulkan" else "OFF"
            cmake_args = [
                "cmake",
                "-S",
                str(src),
                "-B",
                str(build_dir),
                "-G",
                "Ninja",
                "-DCMAKE_BUILD_TYPE=Release",
                "-DGGML_NATIVE=OFF",
                "-DGGML_LLAMAFILE=ON",
                "-DGGML_CCACHE=OFF",
                "-DGGML_BACKEND_DL=OFF",
                "-DGGML_OPENMP=ON",
                "-DBUILD_SHARED_LIBS=OFF",
                "-DCMAKE_POSITION_INDEPENDENT_CODE=ON",
                "-DPARAKEET_SHARED=ON",
                "-DPARAKEET_BUILD_CLI=OFF",
                "-DPARAKEET_BUILD_SERVER=OFF",
                "-DPARAKEET_BUILD_TESTS=OFF",
                "-DPARAKEET_WITH_CED=OFF",
                "-DPARAKEET_WITH_VOICEDETECT=OFF",
                "-DPARAKEET_GGML_CUDA=OFF",
                "-DPARAKEET_GGML_METAL=OFF",
                "-DPARAKEET_GGML_HIP=OFF",
                f"-DPARAKEET_GGML_VULKAN={vk_on}",
                f"-DPARAKEET_VERSION={CMAKE_VERSION}",
                "-DBASH_EXECUTABLE=FALSE",
                "-DCMAKE_SKIP_RPATH=ON",
                "-DCMAKE_SKIP_BUILD_RPATH=ON",
                "-DCMAKE_SKIP_INSTALL_RPATH=ON",
                f"-DCMAKE_C_FLAGS={prefix_flags}",
                f"-DCMAKE_CXX_FLAGS={prefix_flags}",
                f"-DCMAKE_SHARED_LINKER_FLAGS={link_flags}",
            ]
            expected_cache = {
                "CMAKE_BUILD_TYPE": "Release",
                "GGML_NATIVE": "OFF",
                "GGML_LLAMAFILE": "ON",
                "GGML_CCACHE": "OFF",
                "GGML_BACKEND_DL": "OFF",
                "GGML_OPENMP": "ON",
                "BUILD_SHARED_LIBS": "OFF",
                "PARAKEET_SHARED": "ON",
                "PARAKEET_BUILD_CLI": "OFF",
                "PARAKEET_BUILD_SERVER": "OFF",
                "PARAKEET_BUILD_TESTS": "OFF",
                "PARAKEET_WITH_CED": "OFF",
                "PARAKEET_WITH_VOICEDETECT": "OFF",
                "PARAKEET_GGML_CUDA": "OFF",
                "PARAKEET_GGML_METAL": "OFF",
                "PARAKEET_GGML_HIP": "OFF",
                "PARAKEET_GGML_VULKAN": vk_on,
                "PARAKEET_VERSION": CMAKE_VERSION,
            }
            if arch == "x64":
                # Pin x86_64 SIMD explicitly so SOURCE_DATE_EPOCH cannot flip ggml's INS_ENB default.
                # Matches upstream parakeet.cpp v0.6.1 Linux release workflow (AVX2+FMA+F16C+BMI2).
                x64_simd = {
                    "GGML_SSE42": "ON",
                    "GGML_AVX": "ON",
                    "GGML_AVX2": "ON",
                    "GGML_BMI2": "ON",
                    "GGML_FMA": "ON",
                    "GGML_F16C": "ON",
                    "GGML_AVX512": "OFF",
                    "GGML_AVX_VNNI": "OFF",
                }
                for k, v in x64_simd.items():
                    cmake_args.append(f"-D{k}={v}")
                expected_cache.update(x64_simd)
            else:
                cmake_args.append("-DGGML_CPU_ARM_ARCH=armv8-a")
                expected_cache["GGML_CPU_ARM_ARCH"] = "armv8-a"

            run(cmake_args)
            cache_path = build_dir / "CMakeCache.txt"
            assert_cmake_cache(cache_path, expected_cache)
            run(["cmake", "--build", str(build_dir), "--target", "parakeet", "-j", str(args.jobs)])

            built = build_dir / "libparakeet.so"
            if not built.is_file():
                found = [p for p in build_dir.rglob("libparakeet.so") if p.is_file() and not p.is_symlink()]
                if len(found) != 1:
                    raise SystemExit(f"expected exactly one libparakeet.so in {build_dir}, found {found}")
                built = found[0]

            stripped = work / f"libparakeet-{backend}.stripped.so"
            shutil.copy2(built, stripped)
            run(["strip", "--strip-unneeded", str(stripped)])

            elf_report = inspect_elf(built, stripped, build_dir, arch, backend, work_str)
            cache_sha = sha256_file(cache_path)

            stem = f"parakeet-{CATALOG_VERSION}-lib-linux-{backend}-{arch}"
            archive_path = out_dir / f"{stem}.tar.gz"
            entries = [
                ("libparakeet.so", stripped.read_bytes(), 0o755),
                ("LICENSE", (src / "LICENSE").read_bytes(), 0o644),
                ("ggml-LICENSE", (ggml_dir / "LICENSE").read_bytes(), 0o644),
                ("llamafile-LICENSE.txt", llamafile_license.read_bytes(), 0o644),
                ("YaRN-LICENSE.txt", yarn_license.read_bytes(), 0o644),
                ("include/parakeet.h", (src / "include" / "parakeet.h").read_bytes(), 0o644),
                ("include/parakeet_capi.h", (src / "include" / "parakeet_capi.h").read_bytes(), 0o644),
            ]
            write_deterministic_tar_gz(archive_path, stem, entries)

            outputs[f"linux-{backend}-{arch}"] = {
                "stem": stem,
                "archive": archive_path.name,
                "archive_sha256": sha256_file(archive_path),
                "archive_bytes": archive_path.stat().st_size,
                "cmake_cache_sha256": cache_sha,
                "cmake_pinned": expected_cache,
                "elf": elf_report,
            }

            # Free intermediate build tree immediately before building the next backend.
            shutil.rmtree(build_dir)
            stripped.unlink()

    receipt_path = out_dir / f"receipt-{arch}.json"
    receipt = {
        "schema": "solstone.parakeet-lib-linux-build.v1",
        "catalog_version": CATALOG_VERSION,
        "cmake_version": CMAKE_VERSION,
        "arch": arch,
        "inputs": {
            "parakeet": {"commit": PARAKEET_COMMIT, "sha256": PARAKEET_TARBALL_SHA256},
            "ggml": {"commit": GGML_COMMIT, "sha256": GGML_TARBALL_SHA256},
            "patches": patch_records,
        },
        "toolchain": toolchain_versions(),
        "outputs": outputs,
    }
    receipt_path.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(receipt, indent=2))


if __name__ == "__main__":
    main()

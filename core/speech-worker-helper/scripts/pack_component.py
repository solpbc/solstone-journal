#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Validate and deterministically pack a speech-worker-v1 optional component
stage with fail-closed integrity, license, and toolchain checks."""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import os
import pathlib
import re
import struct
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile

VALID_TARGETS = (
    "linux-x86_64",
    "linux-aarch64",
    "macos-arm64",
    "windows-x86_64",
    "windows-aarch64",
)

DETERMINISTIC_MTIME = 1700000000  # 2023-11-14T22:13:20Z
DETERMINISTIC_ZIP_DT = (2023, 11, 14, 22, 13, 20)


def fail(msg: str) -> None:
    print(f"ERROR: {msg}", file=sys.stderr)
    sys.exit(1)


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def extract_elf_comment_rustc_version(data: bytes) -> str:
    """Parse ELF64/ELF32 section headers in pure Python and extract the
    embedded 'rustc version X.Y.Z' string from .comment."""
    if len(data) < 64 or data[:4] != b"\x7fELF":
        fail("Linux worker binary is not a valid ELF file")
    ei_class = data[4]
    ei_data = data[5]
    endian = "<" if ei_data == 1 else ">" if ei_data == 2 else None
    if endian is None:
        fail("Linux worker ELF has unsupported endianness")
    if ei_class == 2:  # ELF64
        e_shoff, = struct.unpack_from(f"{endian}Q", data, 40)
        e_shentsize, e_shnum, e_shstrndx = struct.unpack_from(f"{endian}HHH", data, 58)
        sh_fmt = f"{endian}IIQQQQIIQQ"
    elif ei_class == 1:  # ELF32
        e_shoff, = struct.unpack_from(f"{endian}I", data, 32)
        e_shentsize, e_shnum, e_shstrndx = struct.unpack_from(f"{endian}HHH", data, 46)
        sh_fmt = f"{endian}IIIIIIIIII"
    else:
        fail(f"Linux worker ELF has unsupported class {ei_class}")

    if e_shoff == 0 or e_shnum == 0 or e_shstrndx >= e_shnum:
        fail("Linux worker ELF lacks section headers needed to verify .comment rustc version")

    def read_sh(idx: int) -> tuple[int, int, int]:
        off = e_shoff + idx * e_shentsize
        if off + struct.calcsize(sh_fmt) > len(data):
            fail("Linux worker ELF section header table is truncated")
        fields = struct.unpack_from(sh_fmt, data, off)
        # (sh_name, sh_offset, sh_size)
        return fields[0], fields[4], fields[5]

    _, str_off, str_size = read_sh(e_shstrndx)
    if str_off + str_size > len(data):
        fail("Linux worker ELF section string table is truncated")
    strtab = data[str_off : str_off + str_size]

    comment_bytes = None
    for idx in range(e_shnum):
        sh_name, sh_offset, sh_size = read_sh(idx)
        end = strtab.find(b"\x00", sh_name)
        sec_name = strtab[sh_name : end if end != -1 else len(strtab)]
        if sec_name == b".comment":
            if sh_offset + sh_size > len(data):
                fail("Linux worker ELF .comment section is truncated")
            comment_bytes = data[sh_offset : sh_offset + sh_size]
            break

    if comment_bytes is None:
        fail("Linux worker ELF has no .comment section; cannot verify rustc version")
    m = re.search(rb"rustc version (\d+\.\d+\.\d+)", comment_bytes)
    if not m:
        fail("Linux worker ELF .comment section does not contain a 'rustc version X.Y.Z' string")
    return m.group(1).decode("ascii")


def expected_member_spec(target: str, recipe: dict) -> dict[str, tuple[str, bool]]:
    """Return exact allowed member map: filename -> (role, executable)."""
    if target == "linux-x86_64" or target == "linux-aarch64":
        return {
            "solstone-speech-worker": ("worker_executable", True),
            recipe["runtime"]["unix"][target.replace("-", "_")]["ort_library_name"]: ("onnx_runtime_library", True),
            "LICENSE": ("license", False),
            "ORT-LICENSE": ("license", False),
            "ORT-ThirdPartyNotices.txt": ("third_party_notices", False),
            "THIRD_PARTY_NOTICES.txt": ("third_party_notices", False),
            "RUST-NOTICES.txt": ("third_party_notices", False),
            "RUST-STD-NOTICES.txt": ("third_party_notices", False),
            "LINUX-TOOLCHAIN-NOTICES.txt": ("third_party_notices", False),
            "SOURCE-DIRECTIONS.md": ("source_directions", False),
            "recipe.toml": ("source_directions", False),
        }
    if target == "macos-arm64":
        return {
            "solstone-speech-worker": ("worker_executable", True),
            recipe["runtime"]["unix"]["macos_arm64"]["ort_library_name"]: ("onnx_runtime_library", True),
            "LICENSE": ("license", False),
            "ORT-LICENSE": ("license", False),
            "ORT-ThirdPartyNotices.txt": ("third_party_notices", False),
            "THIRD_PARTY_NOTICES.txt": ("third_party_notices", False),
            "RUST-NOTICES.txt": ("third_party_notices", False),
            "RUST-STD-NOTICES.txt": ("third_party_notices", False),
            "SOURCE-DIRECTIONS.md": ("source_directions", False),
            "recipe.toml": ("source_directions", False),
        }
    if target in ("windows-x86_64", "windows-aarch64"):
        tkey = target.replace("-", "_")
        crt_dlls = recipe["runtime"]["windows"][tkey]["crt_dlls"]
        spec: dict[str, tuple[str, bool]] = {
            "solstone-speech-worker.exe": ("worker_executable", True),
            "onnxruntime.dll": ("onnx_runtime_library", False),
            "LICENSE": ("license", False),
            "ORT-LICENSE": ("license", False),
            "ORT-ThirdPartyNotices.txt": ("third_party_notices", False),
            "THIRD_PARTY_NOTICES.txt": ("third_party_notices", False),
            "RUST-NOTICES.txt": ("third_party_notices", False),
            "RUST-STD-NOTICES.txt": ("third_party_notices", False),
            "MSVC-NOTICE.md": ("third_party_notices", False),
            "SOURCE-DIRECTIONS.md": ("source_directions", False),
            "recipe.toml": ("source_directions", False),
        }
        for dll in sorted(crt_dlls.keys()):
            spec[dll] = ("crt_runtime_library", False)
        if target == "windows-aarch64":
            spec["KLEIDIAI-LICENSE.txt"] = ("license", False)
        return spec
    fail(f"unsupported target: {target}")
    raise AssertionError("unreachable")


WINDOWS_OPS_LABELS = {
    "indic-required-operators.config": "indic-37ops",
    "speech-required-operators.config": "speech-55ops",
    "speech-v3-required-operators.config": "speech-59ops",
}


def target_metadata(target: str, recipe: dict) -> tuple[str, str, str]:
    """Return (onnxruntime_version, min_os, enabled_ops) as the recipe states them."""
    unix = recipe["runtime"]["unix"]["version"]
    if target in ("linux-x86_64", "linux-aarch64"):
        return (unix, "glibc-2.28", f"ort-{unix}-cpu-full")
    if target == "macos-arm64":
        return (unix, "macos-15.0", f"ort-{unix}-cpu-full")
    if target in ("windows-x86_64", "windows-aarch64"):
        windows = recipe["runtime"]["windows"]
        config = pathlib.PurePosixPath(windows["reduced_ops_config"]).name
        if config not in WINDOWS_OPS_LABELS:
            fail(f"no operator label for {config}; add it to WINDOWS_OPS_LABELS")
        version = windows["version"]
        return (version, "windows-11", f"ort-{version}-cpu-{WINDOWS_OPS_LABELS[config]}")
    fail(f"unsupported target: {target}")
    raise AssertionError("unreachable")


def validate_stage(
    repo_root: pathlib.Path,
    stage_dir: pathlib.Path,
    target: str,
    rustc_version: str,
    recipe: dict,
    recipe_bytes: bytes,
) -> tuple[dict[str, bytes], dict[str, tuple[str, bool]]]:
    if not stage_dir.is_dir() or stage_dir.is_symlink():
        fail(f"--stage-dir must be a plain directory: {stage_dir}")

    spec = expected_member_spec(target, recipe)
    entries = sorted(stage_dir.iterdir(), key=lambda p: p.name)
    files_data: dict[str, bytes] = {}
    for entry in entries:
        if entry.is_symlink():
            fail(f"symlink forbidden in component stage: {entry.name}")
        if entry.name == "component-manifest.json":
            continue
        if not entry.is_file():
            fail(f"unexpected subdirectory or non-regular file in component stage: {entry.name}")
        if entry.name not in spec:
            fail(f"undeclared or forbidden file in {target} component stage: {entry.name}")
        data = entry.read_bytes()
        if len(data) == 0:
            fail(f"zero-byte file in component stage: {entry.name}")
        files_data[entry.name] = data

    missing = sorted(set(spec.keys()) - set(files_data.keys()))
    if missing:
        fail(f"component stage for {target} is missing required members: {', '.join(missing)}")

    # Exact SHA-256 verification of shared notices & recipe.toml
    def assert_sha(name: str, expected: str, label: str) -> None:
        got = sha256_bytes(files_data[name])
        if got != expected:
            fail(f"{label} ({name}) sha256 mismatch: expected {expected}, got {got}")

    assert_sha("LICENSE", recipe["notices"]["license_sha256"], "AGPL LICENSE")
    assert_sha("ORT-LICENSE", recipe["notices"]["ort_license_sha256"], "ORT-LICENSE")
    assert_sha("recipe.toml", sha256_bytes(recipe_bytes), "recipe.toml")

    if target.startswith("windows-"):
        assert_sha(
            "ORT-ThirdPartyNotices.txt",
            recipe["notices"]["ort_125_third_party_notices_sha256"],
            "Windows ORT 1.25.0 ThirdPartyNotices.txt",
        )
        tkey = target.replace("-", "_")
        tcfg = recipe["runtime"]["windows"][tkey]
        assert_sha("MSVC-NOTICE.md", tcfg["msvc_notice_sha256"], f"{target} MSVC-NOTICE.md")
        for dll_name, expected_dll_sha in sorted(tcfg["crt_dlls"].items()):
            assert_sha(
                dll_name,
                expected_dll_sha,
                f"unmodified Microsoft CRT DLL {dll_name} (never modify or re-sign)",
            )
        if target == "windows-aarch64":
            assert_sha(
                "KLEIDIAI-LICENSE.txt",
                recipe["runtime"]["windows"]["arm64_kleidiai_license_sha256"],
                "Arm KleidiAI v1.20.0 Apache-2.0.txt",
            )
    else:
        assert_sha(
            "ORT-ThirdPartyNotices.txt",
            recipe["notices"]["ort_132_third_party_notices_sha256" if recipe["runtime"]["unix"]["version"]=="1.32.0" else "ort_131_third_party_notices_sha256"],
            "Unix ORT ThirdPartyNotices.txt",
        )
        if target.startswith("linux-"):
            tkey = target.replace("-", "_")
            assert_sha(
                recipe["runtime"]["unix"][tkey]["ort_library_name"],
                recipe["runtime"]["unix"][tkey]["ort_library_sha256"],
                f"{target} runtime library",
            )

    # Check SOURCE-DIRECTIONS.md stamped commit URL & absence of invalid flags
    sd_text = files_data["SOURCE-DIRECTIONS.md"].decode("utf-8")
    if "UNSTAMPED" in sd_text:
        fail("SOURCE-DIRECTIONS.md still contains UNSTAMPED placeholder; run generate_notices.py first")
    if "onnxruntime_ENABLE_TELEMETRY" in sd_text:
        fail("SOURCE-DIRECTIONS.md contains ineffective onnxruntime_ENABLE_TELEMETRY flag")
    if not re.search(
        r"https://github\.com/solpbc/solstone-journal/tree/[0-9a-f]{40}/core/speech-worker-helper",
        sd_text,
    ):
        fail("SOURCE-DIRECTIONS.md is missing pinned 40-hex GitHub corresponding source URL")

    # Check THIRD_PARTY_NOTICES.txt for C1 (kissfft copyright + BSD-3-Clause text) and C2 (openfst URL)
    tpn_text = files_data["THIRD_PARTY_NOTICES.txt"].decode("utf-8")
    if (
        "Mark Borgerding" not in tpn_text
        or "LICENSES/BSD-3-Clause" not in tpn_text
        or "Redistribution and use in source and binary forms" not in tpn_text
    ):
        fail("THIRD_PARTY_NOTICES.txt is missing kissfft copyright or LICENSES/BSD-3-Clause text")
    openfst = next(d for d in recipe["source"]["fetchcontent_deps"] if d["name"] == "openfst")
    tag = "v" + openfst["version"].removeprefix("v")
    if not openfst["url"].endswith(f"/tags/{tag}.tar.gz") or openfst["url"] not in tpn_text:
        fail("THIRD_PARTY_NOTICES.txt is missing the pinned openfst source")
    if "sherpa-cohere-v1" in recipe.get("adapters", []):
        for credit in ("cohere_asr_v2", "Copyright (c) 2019 Yibo Cai", "Copyright 2022 Google LLC"):
            if credit not in tpn_text:
                fail(f"THIRD_PARTY_NOTICES.txt missing credit: {credit}")

    # Check RUST-NOTICES.txt contains header and all 22 linked runtime crates
    rn_text = files_data["RUST-NOTICES.txt"].decode("utf-8")
    if not rn_text.startswith("THIRD-PARTY RUST RUNTIME CRATE NOTICES\n"):
        fail("RUST-NOTICES.txt is missing expected header")
    for crate_name in (
        "block-buffer", "cfg-if", "cpufeatures", "crypto-common", "digest",
        "equivalent", "foldhash", "generic-array", "hashbrown", "indexmap",
        "itoa", "libc", "memchr", "serde", "serde_core", "serde_json",
        "sha2", "tinyvec", "tinyvec_macros", "typenum",
        "unicode-normalization", "zmij",
    ):
        if f"Crate:      {crate_name} " not in rn_text:
            fail(f"RUST-NOTICES.txt is missing runtime crate section for {crate_name}")

    # Check RUST-STD-NOTICES.txt matches --rustc-version and carries all 4 required sections
    rstd_text = files_data["RUST-STD-NOTICES.txt"].decode("utf-8")
    if not rstd_text.startswith(f"Rust standard library {rustc_version}\n"):
        fail(
            f"RUST-STD-NOTICES.txt header does not match --rustc-version {rustc_version}"
        )
    for part in ("COPYRIGHT", "LICENSE-MIT", "LICENSE-APACHE", "COPYRIGHT-library.html"):
        if f"Rust {rustc_version}: {part}" not in rstd_text:
            fail(f"RUST-STD-NOTICES.txt is missing 'Rust {rustc_version}: {part}'")

    # On Linux, enforce ELF .comment rustc version matches --rustc-version & RUST-STD-NOTICES.txt
    if target.startswith("linux-"):
        elf_rustc = extract_elf_comment_rustc_version(files_data["solstone-speech-worker"])
        if elf_rustc != rustc_version:
            fail(
                f"Linux worker ELF .comment reports rustc {elf_rustc}, "
                f"which disagrees with --rustc-version {rustc_version} / RUST-STD-NOTICES.txt"
            )
        ltn_text = files_data["LINUX-TOOLCHAIN-NOTICES.txt"].decode("utf-8")
        for req_hdr in ("Zig 0.16.0: LICENSE", "LLVM libc++", "LLVM libc++abi", "LLVM libunwind"):
            if req_hdr not in ltn_text:
                fail(f"LINUX-TOOLCHAIN-NOTICES.txt is missing {req_hdr!r}")

    return files_data, spec


def write_deterministic_tar_zst(
    out_path: pathlib.Path,
    members: list[tuple[str, bytes, bool]],
) -> None:
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w", format=tarfile.PAX_FORMAT) as tf:
        for name, data, is_exec in members:
            ti = tarfile.TarInfo(name=name)
            ti.size = len(data)
            ti.mtime = DETERMINISTIC_MTIME
            ti.uid = 0
            ti.gid = 0
            ti.uname = ""
            ti.gname = ""
            ti.mode = 0o755 if is_exec else 0o644
            tf.addfile(ti, io.BytesIO(data))
    tar_bytes = buf.getvalue()

    out_path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp_name = tempfile.mkstemp(prefix=f".{out_path.name}.", dir=out_path.parent)
    os.close(fd)
    tmp_path = pathlib.Path(tmp_name)
    try:
        proc = subprocess.run(
            ["zstd", "-19", "-q", "--no-progress", "-f", "-o", str(tmp_path)],
            input=tar_bytes,
            capture_output=True,
            check=False,
        )
        if proc.returncode != 0:
            fail(f"zstd compression failed (exit {proc.returncode}): {proc.stderr.decode('utf-8', 'replace')}")
        os.chmod(tmp_path, 0o644)
        os.replace(tmp_path, out_path)
    except BaseException:
        tmp_path.unlink(missing_ok=True)
        raise


def write_deterministic_zip(
    out_path: pathlib.Path,
    members: list[tuple[str, bytes, bool]],
) -> None:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp_name = tempfile.mkstemp(prefix=f".{out_path.name}.", dir=out_path.parent)
    os.close(fd)
    tmp_path = pathlib.Path(tmp_name)
    try:
        with zipfile.ZipFile(tmp_path, mode="w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
            for name, data, is_exec in members:
                zi = zipfile.ZipInfo(filename=name, date_time=DETERMINISTIC_ZIP_DT)
                zi.compress_type = zipfile.ZIP_DEFLATED
                zi.create_system = 3  # Unix permissions metadata
                zi.external_attr = (0o100755 if is_exec else 0o100644) << 16
                zf.writestr(zi, data)
        os.chmod(tmp_path, 0o644)
        os.replace(tmp_path, out_path)
    except BaseException:
        tmp_path.unlink(missing_ok=True)
        raise


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--repo-root", required=True, type=pathlib.Path)
    ap.add_argument("--stage-dir", required=True, type=pathlib.Path)
    ap.add_argument("--target", required=True, choices=VALID_TARGETS)
    ap.add_argument("--compiler", required=True)
    ap.add_argument("--rustc-version", required=True)
    ap.add_argument("--component-version", choices=("v1", "v2", "v3", "v4"), default="v1")
    ap.add_argument("--out-archive", required=True, type=pathlib.Path)
    ap.add_argument("--out-manifest", type=pathlib.Path, default=None)
    args = ap.parse_args()

    repo_root = args.repo_root.resolve()
    recipe_name = "recipe.toml" if args.component_version == "v1" else f"recipe-{args.component_version}.toml"
    recipe_bytes = (repo_root / "core/speech-worker-helper" / recipe_name).read_bytes()
    recipe = tomllib.loads(recipe_bytes.decode("utf-8"))

    if args.target.startswith("windows-"):
        if args.out_archive.suffix != ".zip":
            fail(f"Windows target {args.target} must pack to a .zip archive, got {args.out_archive}")
    else:
        if not args.out_archive.name.endswith(".tar.zst"):
            fail(f"Unix target {args.target} must pack to a .tar.zst archive, got {args.out_archive}")

    files_data, spec = validate_stage(
        repo_root, args.stage_dir, args.target, args.rustc_version, recipe, recipe_bytes
    )

    ort_ver, min_os, enabled_ops = target_metadata(args.target, recipe)
    manifest_files = []
    for name in sorted(files_data.keys()):
        role, is_exec = spec[name]
        data = files_data[name]
        manifest_files.append(
            {
                "role": role,
                "path": name,
                "bytes": len(data),
                "sha256": sha256_bytes(data),
                "executable": is_exec,
            }
        )

    adapters = list(recipe.get("adapters", ["sherpa-nemo-ctc-v1"]))
    manifest = {
        "schema": "solstone.speech-component.v1",
        "component_id": f"speech-worker-{args.component_version}-{args.target}",
        "target": args.target,
        "helper_protocol": "speech-worker-v1",
        "protocol_version": 1,
        "adapters": adapters,
        "worker_version": "0.1.0",
        "sherpa_onnx_version": recipe["source"]["sherpa_onnx"]["version"],
        "onnxruntime_version": ort_ver,
        "min_os": min_os,
        "compiler": args.compiler,
        "provider": "cpu",
        "enabled_ops": enabled_ops,
        "files": manifest_files,
    }
    manifest_bytes = (json.dumps(manifest, indent=2) + "\n").encode("utf-8")

    # Atomically write component-manifest.json into stage_dir and optional out_manifest
    for dest in [args.stage_dir / "component-manifest.json"] + (
        [args.out_manifest] if args.out_manifest else []
    ):
        dest.parent.mkdir(parents=True, exist_ok=True)
        fd, tmp_name = tempfile.mkstemp(prefix=f".{dest.name}.", dir=dest.parent)
        tmp_path = pathlib.Path(tmp_name)
        try:
            with os.fdopen(fd, "wb") as f:
                f.write(manifest_bytes)
                f.flush()
                os.fsync(f.fileno())
            os.chmod(tmp_path, 0o644)
            os.replace(tmp_path, dest)
        except BaseException:
            tmp_path.unlink(missing_ok=True)
            raise

    archive_members: list[tuple[str, bytes, bool]] = [
        ("component-manifest.json", manifest_bytes, False)
    ] + [(name, files_data[name], spec[name][1]) for name in sorted(files_data.keys())]
    archive_members.sort(key=lambda item: item[0])

    if args.target.startswith("windows-"):
        write_deterministic_zip(args.out_archive, archive_members)
    else:
        write_deterministic_tar_zst(args.out_archive, archive_members)

    archive_bytes = args.out_archive.read_bytes()
    print(
        json.dumps(
            {
                "target": args.target,
                "archive_path": str(args.out_archive),
                "archive_bytes": len(archive_bytes),
                "archive_sha256": sha256_bytes(archive_bytes),
                "manifest_sha256": sha256_bytes(manifest_bytes),
                "member_count": len(manifest_files),
                "files": manifest_files,
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    main()

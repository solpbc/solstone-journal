#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Generate and verify all third-party notice and source-direction files for a
speech-worker-v1 optional component stage."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import pathlib
import re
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

FIRST_PARTY_CRATES = {
    "solstone-speech-worker",
    "solstone-core-speech-wire",
}

BUILD_AND_PROCMACRO_CRATES = {
    "cc",
    "find-msvc-tools",
    "proc-macro2",
    "quote",
    "serde_derive",
    "shlex",
    "syn",
    "unicode-ident",
    "version_check",
}

RUNTIME_CRATES = {
    "block-buffer",
    "cfg-if",
    "cpufeatures",
    "crypto-common",
    "digest",
    "equivalent",
    "foldhash",
    "generic-array",
    "hashbrown",
    "indexmap",
    "itoa",
    "libc",
    "memchr",
    "serde",
    "serde_core",
    "serde_json",
    "sha2",
    "tinyvec",
    "tinyvec_macros",
    "typenum",
    "unicode-normalization",
    "zmij",
}

# Exact license members to extract from each pinned C/C++ upstream archive.
CPP_LICENSE_MEMBERS: dict[str, list[str]] = {
    "sherpa-onnx": ["sherpa-onnx-2.0.3/LICENSE"],
    "kaldi-native-fbank": ["kaldi-native-fbank-1.23.1/LICENSE"],
    "kissfft": [
        "kissfft-febd4caeed32e33ad8b2e0bb5ea77542c40f18ec/COPYING",
        "kissfft-febd4caeed32e33ad8b2e0bb5ea77542c40f18ec/LICENSES/BSD-3-Clause",
        "kissfft-febd4caeed32e33ad8b2e0bb5ea77542c40f18ec/LICENSES/Unlicense",
    ],
    "eigen": [
        "eigen-5.0.1/COPYING.README",
        "eigen-5.0.1/COPYING.MPL2",
        "eigen-5.0.1/COPYING.BSD",
        "eigen-5.0.1/COPYING.MINPACK",
        "eigen-5.0.1/COPYING.APACHE",
    ],
    "kaldi_native_io": ["kaldi_native_io-1.23.2/LICENSE"],
    "openfst": [
        "openfst-1.8.5-2026-07-09/COPYING",
        "openfst-1.8.5-2026-07-09/AUTHORS",
    ],
    "utf8proc": ["utf8proc-2.12.0/LICENSE.md"],
    "kaldifst": ["kaldifst-1.9.0/LICENSE"],
    "kaldi-decoder": ["kaldi-decoder-0.4.0/LICENSE"],
    "kaldi-hmm-gmm": ["kaldi-hmm-gmm-1.2.1/LICENSE"],
    "simple-sentencepiece": ["simple-sentencepiece-0.7/LICENSE"],
    "nlohmann-json": ["json-3.12.0/LICENSE.MIT"],
}


def fail(msg: str) -> None:
    print(f"ERROR: {msg}", file=sys.stderr)
    sys.exit(1)


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def atomic_write_bytes(dest: pathlib.Path, data: bytes) -> None:
    dest.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp_name = tempfile.mkstemp(prefix=f".{dest.name}.", dir=dest.parent)
    tmp_path = pathlib.Path(tmp_name)
    try:
        with os.fdopen(fd, "wb") as f:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
        os.chmod(tmp_path, 0o644)
        os.replace(tmp_path, dest)
    except BaseException:
        tmp_path.unlink(missing_ok=True)
        raise


def read_archive_member(archive_path: pathlib.Path, member: str) -> bytes:
    if archive_path.suffix == ".zip":
        with zipfile.ZipFile(archive_path) as zf:
            try:
                return zf.read(member)
            except KeyError:
                fail(f"archive {archive_path} is missing expected license member {member}")
    else:
        with tarfile.open(archive_path) as tf:
            try:
                ti = tf.getmember(member)
            except KeyError:
                fail(f"archive {archive_path} is missing expected license member {member}")
            f = tf.extractfile(ti)
            if f is None:
                fail(f"archive member {member} in {archive_path} is not a regular file")
            return f.read()


def index_archives_by_sha256(
    sherpa_archive: pathlib.Path, deps_dir: pathlib.Path
) -> dict[str, pathlib.Path]:
    by_sha: dict[str, pathlib.Path] = {}
    candidates = [sherpa_archive]
    if not deps_dir.is_dir():
        fail(f"--sherpa-deps-dir does not exist or is not a directory: {deps_dir}")
    for p in sorted(deps_dir.iterdir()):
        if p.is_file():
            candidates.append(p)
    for p in candidates:
        if not p.is_file():
            fail(f"expected archive file does not exist: {p}")
        by_sha[sha256_file(p)] = p
    return by_sha


def build_cpp_notices(
    recipe: dict,
    sherpa_archive: pathlib.Path,
    deps_dir: pathlib.Path,
    component_version: str = "v1",
) -> bytes:
    by_sha = index_archives_by_sha256(sherpa_archive, deps_dir)
    expected_kissfft_bsd3 = recipe["notices"]["kissfft_bsd3_sha256"]

    entries = [
        {
            "name": "sherpa-onnx",
            "version": recipe["source"]["sherpa_onnx"]["version"],
            "license": recipe["source"]["sherpa_onnx"]["license"],
            "url": recipe["source"]["sherpa_onnx"]["url"],
            "sha256": recipe["source"]["sherpa_onnx"]["sha256"],
        }
    ] + list(recipe["source"]["fetchcontent_deps"])

    lines: list[str] = [
        "THIRD-PARTY SOFTWARE NOTICES AND LICENSES",
        f"solstone-speech-worker (speech-worker-{component_version})",
        "",
        "This file contains the verbatim license and copyright notices for",
        f"sherpa-onnx {recipe['source']['sherpa_onnx']['version']} and pinned static C/C++ dependencies compiled into",
        "the optional native speech worker binary.",
        "",
        "Additional notices ship alongside this file in the same component directory:",
        "- LICENSE: AGPL-3.0-only for solstone-speech-worker helper-owned source.",
        "- RUST-NOTICES.txt: third-party linked Rust runtime crate notices and flat-OR elections.",
        "- RUST-STD-NOTICES.txt: Rust standard library notices for the compiler that built the binary.",
        "- ORT-LICENSE and ORT-ThirdPartyNotices.txt: private ONNX Runtime library notices.",
        "- LINUX-TOOLCHAIN-NOTICES.txt (Linux builds only): Zig 0.16.0 and static LLVM libc++, libc++abi, and libunwind notices.",
        "- MSVC-NOTICE.md (Windows builds only): Microsoft Visual C++ 14.44.35112 redistributable runtime notice.",
        "- KLEIDIAI-LICENSE.txt (Windows ARM64 builds only): Arm KleidiAI v1.20.0 Apache-2.0 license.",
        "- SOURCE-DIRECTIONS.md and recipe.toml: corresponding source locations, pins, and build instructions.",
        "",
    ]

    if component_version == "v3":
        lines.extend([
            "Word timing in align.cc follows Transformers cohere_asr_v2 (Apache-2.0).",
            "Copyright 2026 Cohere and the HuggingFace Inc. team. All rights reserved.",
            "Rewritten in C++ by sol pbc. See the Apache License below.",
            "",
            "utf8_range (linked through protobuf)",
            """MIT License

Copyright (c) 2019 Yibo Cai
Copyright 2022 Google LLC

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.""",
            "",
        ])
    kissfft_bsd3_verified = False
    for entry in entries:
        name = entry["name"]
        expected_sha = entry["sha256"]
        archive_path = by_sha.get(expected_sha)
        if archive_path is None:
            fail(
                f"missing or SHA-256-mismatched archive for {name} {entry['version']}: "
                f"expected sha256={expected_sha} under {sherpa_archive.parent} / {deps_dir}"
            )
        members = CPP_LICENSE_MEMBERS.get(name)
        if not members:
            fail(f"no license member mapping defined for C/C++ dependency {name}")
        lines.append("=" * 78)
        lines.append(f"Component: {name} ({entry['version']})")
        lines.append(f"License:   {entry['license']}")
        lines.append(f"Source:    {entry['url']}")
        lines.append(f"SHA-256:   {expected_sha}")
        lines.append("=" * 78)
        lines.append("")
        for member in members:
            if component_version == "v3" and name in {"sherpa-onnx","kaldi-native-fbank","kaldifst","openfst","kaldi-decoder","kaldi-hmm-gmm"}:
                member = f"{name}-{entry['version']}/{member.split('/', 1)[1]}"
            raw = read_archive_member(archive_path, member)
            if not raw:
                fail(f"empty license member {member} in {archive_path}")
            if member.endswith("LICENSES/BSD-3-Clause") and name == "kissfft":
                got = sha256_bytes(raw)
                if got != expected_kissfft_bsd3:
                    fail(
                        f"kissfft LICENSES/BSD-3-Clause sha256 mismatch: "
                        f"expected {expected_kissfft_bsd3}, got {got}"
                    )
                kissfft_bsd3_verified = True
            text = raw.decode("utf-8").replace("\r\n", "\n").rstrip("\n")
            lines.append(f"--- {member} ---")
            lines.append(text)
            lines.append("")

    if not kissfft_bsd3_verified:
        fail("internal check failed: kissfft LICENSES/BSD-3-Clause was not verified")

    output = "\n".join(lines).rstrip("\n") + "\n"
    if "sherpa-onnx-2026-07-09" in output:
        fail("broken openfst tag sherpa-onnx-2026-07-09 leaked into THIRD_PARTY_NOTICES.txt")
    return output.encode("utf-8")


def elect_rust_license(expr: str) -> str:
    tokens = [part.strip() for part in expr.split(" OR ")]
    if "MIT" in tokens:
        return "MIT"
    if expr == "Zlib":
        return "Zlib"
    fail(f"unsupported or non-elected Rust license expression: {expr!r}")
    raise AssertionError("unreachable")


def build_rust_notices(repo_root: pathlib.Path, component_version: str = "v1") -> bytes:
    lock_path = repo_root / "core/speech-worker-helper/Cargo.lock"
    sources_path = repo_root / "core/distribution/windows-rust-sources.json"
    notices_path = repo_root / "core/distribution/windows-rust-NOTICES.txt"

    lock = tomllib.loads(lock_path.read_text(encoding="utf-8"))
    sources = json.loads(sources_path.read_text(encoding="utf-8"))
    notices_bytes = notices_path.read_bytes()

    expected_notices_sha = sources.get("notices_sha256")
    actual_notices_sha = sha256_bytes(notices_bytes)
    if actual_notices_sha != expected_notices_sha:
        fail(
            f"core/distribution/windows-rust-NOTICES.txt sha256 mismatch against "
            f"windows-rust-sources.json: expected {expected_notices_sha}, got {actual_notices_sha}"
        )

    notice_slices = {
        item["sha256"]: (item["byte_start_inclusive"], item["byte_end_exclusive"], item["bytes"])
        for item in sources["notice_texts"]
    }
    by_nv = {(pkg["name"], pkg["version"]): pkg for pkg in sources["packages"]}

    seen_runtime: list[tuple[str, str, str]] = []
    unaccounted: list[str] = []
    for pkg in lock["package"]:
        name = pkg["name"]
        ver = pkg["version"]
        if name in FIRST_PARTY_CRATES or name in BUILD_AND_PROCMACRO_CRATES:
            continue
        if name in RUNTIME_CRATES:
            seen_runtime.append((name, ver, pkg.get("checksum", "")))
        else:
            unaccounted.append(f"{name}@{ver}")

    if unaccounted:
        fail(
            f"unaccounted Cargo.lock crates (update classification before shipping): "
            f"{', '.join(sorted(unaccounted))}"
        )
    seen_names = {n for n, _, _ in seen_runtime}
    missing_expected = sorted(RUNTIME_CRATES - seen_names)
    if missing_expected:
        fail(f"expected runtime crates missing from Cargo.lock: {', '.join(missing_expected)}")

    seen_runtime.sort(key=lambda item: (item[0], item[1]))

    lines: list[str] = [
        "THIRD-PARTY RUST RUNTIME CRATE NOTICES",
        f"solstone-speech-worker (speech-worker-{component_version})",
        "",
        "This file covers the 22 linked third-party Rust runtime crates in",
        "core/speech-worker-helper/Cargo.lock across the five desktop targets",
        "(libc is linked on linux-aarch64 and macos-arm64; the remaining 21 crates",
        "are linked on all five targets). Build-only and proc-macro crates are",
        "excluded because they are not linked into the distributed binary.",
        "",
        "Flat-OR license elections:",
    ]

    resolved_records = []
    for name, ver, lock_checksum in seen_runtime:
        rec = by_nv.get((name, ver))
        if rec is None:
            fail(
                f"runtime crate {name}@{ver} from core/speech-worker-helper/Cargo.lock "
                f"is missing from core/distribution/windows-rust-sources.json"
            )
        if rec.get("notice_status") != "texts-acquired":
            fail(f"runtime crate {name}@{ver} notice_status is {rec.get('notice_status')!r}, expected 'texts-acquired'")
        if rec.get("archive_sha256") != lock_checksum:
            fail(
                f"Cargo.lock checksum mismatch for {name}@{ver}: "
                f"Cargo.lock={lock_checksum}, windows-rust-sources.json={rec.get('archive_sha256')}"
            )
        expr = rec["license_expression"]
        elected = elect_rust_license(expr)
        refs = rec.get("notice_references") or []
        if not refs:
            fail(f"runtime crate {name}@{ver} has zero notice_references in windows-rust-sources.json")
        lines.append(f"- {name} {ver}: {expr} -> elected {elected}")
        resolved_records.append((name, ver, lock_checksum, rec, expr, elected, refs))

    lines.append("")
    for name, ver, lock_checksum, rec, expr, elected, refs in resolved_records:
        lines.append("=" * 78)
        lines.append(f"Crate:      {name} {ver}")
        lines.append(f"License:    {expr} (elected: {elected})")
        if rec.get("repository"):
            lines.append(f"Repository: {rec['repository']}")
        lines.append(f"Crate SHA:  {lock_checksum}")
        lines.append("=" * 78)
        lines.append("")
        for ref in refs:
            ref_sha = ref["sha256"]
            span = notice_slices.get(ref_sha)
            if span is None:
                fail(f"notice text sha256 {ref_sha} for {name}@{ver} missing from notice_texts index")
            start, end, expected_len = span
            raw = notices_bytes[start:end]
            if not raw or len(raw) != expected_len or sha256_bytes(raw) != ref_sha:
                fail(
                    f"corrupted notice slice for {name}@{ver} ({ref.get('source', {}).get('member')}): "
                    f"expected len={expected_len} sha256={ref_sha}, got len={len(raw)} sha256={sha256_bytes(raw)}"
                )
            member = ref.get("source", {}).get("member", "notice")
            text = raw.decode("utf-8").replace("\r\n", "\n").rstrip("\n")
            lines.append(f"--- {name}-{ver}/{member} (SHA-256 {ref_sha}) ---")
            lines.append(text)
            lines.append("")

    return ("\n".join(lines).rstrip("\n") + "\n").encode("utf-8")


def build_rust_std_notices(
    repo_root: pathlib.Path,
    recipe: dict,
    rust_std_version: str,
    rust_std_dir: pathlib.Path | None,
) -> bytes:
    pins = recipe["toolchain"]["rust_std"].get(rust_std_version)
    if pins is None:
        fail(
            f"unsupported --rust-std-version {rust_std_version!r}; "
            f"pinned versions: {', '.join(sorted(recipe['toolchain']['rust_std'].keys()))}"
        )

    parts_spec = [
        ("COPYRIGHT", "copyright_sha256"),
        ("LICENSE-MIT", "license_mit_sha256"),
        ("LICENSE-APACHE", "license_apache_sha256"),
        ("COPYRIGHT-library.html", "copyright_library_html_sha256"),
    ]
    extracted: list[tuple[str, bytes]] = []

    if rust_std_dir is not None:
        if not rust_std_dir.is_dir():
            fail(f"--rust-std-dir does not exist or is not a directory: {rust_std_dir}")
        for filename, pin_key in parts_spec:
            p = rust_std_dir / filename
            if not p.is_file():
                fail(f"missing Rust {rust_std_version} std notice file: {p}")
            raw = p.read_bytes()
            got = sha256_bytes(raw)
            expected = pins[pin_key]
            if got != expected:
                fail(
                    f"Rust {rust_std_version} {filename} sha256 mismatch: "
                    f"expected {expected}, got {got}"
                )
            extracted.append((filename, raw))
    elif rust_std_version == "1.97.1":
        tpn_path = repo_root / "THIRD_PARTY_NOTICES.md"
        if not tpn_path.is_file():
            fail(f"repository THIRD_PARTY_NOTICES.md missing: {tpn_path}")
        tpn_text = tpn_path.read_text(encoding="utf-8")
        marker = "## Rust standard library 1.97.1\n"
        if marker not in tpn_text:
            fail("THIRD_PARTY_NOTICES.md is missing '## Rust standard library 1.97.1' section")
        sec = tpn_text.split(marker, 1)[1]
        next_h2 = re.search(r"\n## ", sec)
        if next_h2:
            sec = sec[: next_h2.start()]
        for filename, pin_key in parts_spec:
            m = re.search(
                rf"Rust 1\.97\.1: {re.escape(filename)}\n\n```(?:text|html)?\n(.*?)\n```",
                sec,
                re.S,
            )
            if not m:
                fail(
                    f"THIRD_PARTY_NOTICES.md Rust 1.97.1 section is missing fenced block for {filename}"
                )
            raw = m.group(1).encode("utf-8")
            got = sha256_bytes(raw)
            expected = pins[pin_key]
            if got != expected:
                fail(
                    f"Rust 1.97.1 {filename} sha256 mismatch in THIRD_PARTY_NOTICES.md: "
                    f"expected {expected}, got {got}"
                )
            extracted.append((filename, raw))
    else:
        fail(
            f"--rust-std-dir is required for --rust-std-version {rust_std_version} "
            f"(only 1.97.1 can be extracted from repository THIRD_PARTY_NOTICES.md)"
        )

    lines: list[str] = [
        f"Rust standard library {rust_std_version}",
        f"Source: {pins['source_url']}",
        "",
        "This file reproduces the four-file Rust standard library notice bundle",
        f"for rustc {rust_std_version}, matching the compiler that built this binary.",
        "",
    ]
    for filename, raw in extracted:
        lines.append("=" * 78)
        lines.append(f"Rust {rust_std_version}: {filename}")
        lines.append("=" * 78)
        lines.append(raw.decode("utf-8").replace("\r\n", "\n").rstrip("\n"))
        lines.append("")
    return ("\n".join(lines).rstrip("\n") + "\n").encode("utf-8")


def build_linux_toolchain_notices(recipe: dict, zig_dir: pathlib.Path) -> bytes:
    if not zig_dir.is_dir():
        fail(f"--zig-licenses-dir does not exist or is not a directory: {zig_dir}")
    pins = recipe["toolchain"]["linux_zig"]
    ver = pins["version"]

    specs = [
        (
            f"Zig {ver}: LICENSE",
            ["LICENSE"],
            pins["license_sha256"],
        ),
        (
            f"LLVM libc++ (bundled in Zig {ver}): LICENSE.TXT",
            ["libcxx-LICENSE.TXT", "lib/libcxx/LICENSE.TXT"],
            pins["libcxx_license_sha256"],
        ),
        (
            f"LLVM libc++abi (bundled in Zig {ver}): LICENSE.TXT",
            ["libcxxabi-LICENSE.TXT", "lib/libcxxabi/LICENSE.TXT"],
            pins["libcxxabi_license_sha256"],
        ),
        (
            f"LLVM libunwind (bundled in Zig {ver}): LICENSE.TXT",
            ["libunwind-LICENSE.TXT", "lib/libunwind/LICENSE.TXT"],
            pins["libunwind_license_sha256"],
        ),
    ]

    lines: list[str] = [
        "LINUX ZIG-GNU TOOLCHAIN RUNTIME NOTICES",
        "solstone-speech-worker (linux-x86_64 and linux-aarch64 builds only)",
        "",
        f"Linux builds of solstone-speech-worker are compiled and linked with Zig {ver}",
        "targeting glibc 2.28 and statically link LLVM libc++, libc++abi, and libunwind.",
        "System glibc is dynamically linked and not bundled.",
        "",
    ]

    for title, rel_candidates, expected_sha in specs:
        found = None
        for rel in rel_candidates:
            cand = zig_dir / rel
            if cand.is_file():
                found = cand
                break
        if found is None:
            fail(
                f"missing Linux toolchain license file for {title}; "
                f"looked for {', '.join(rel_candidates)} under {zig_dir}"
            )
        raw = found.read_bytes()
        got = sha256_bytes(raw)
        if got != expected_sha:
            fail(
                f"Linux toolchain license sha256 mismatch for {found}: "
                f"expected {expected_sha}, got {got}"
            )
        lines.append("=" * 78)
        lines.append(title)
        lines.append(f"SHA-256: {expected_sha}")
        lines.append("=" * 78)
        lines.append(raw.decode("utf-8").replace("\r\n", "\n").rstrip("\n"))
        lines.append("")

    return ("\n".join(lines).rstrip("\n") + "\n").encode("utf-8")


def build_stamped_source_directions(
    repo_root: pathlib.Path,
    source_commit: str,
    component_version: str = "v1",
) -> bytes:
    if not re.fullmatch(r"[0-9a-f]{40}", source_commit):
        fail(f"--source-commit must be a 40-character lowercase hex SHA, got {source_commit!r}")
    src_name = "SOURCE-DIRECTIONS.md" if component_version == "v1" else f"SOURCE-DIRECTIONS-{component_version}.md"
    src_path = repo_root / "core/speech-worker-helper" / src_name
    text = src_path.read_text(encoding="utf-8")
    placeholder = "Source commit: UNSTAMPED"
    if placeholder not in text:
        fail(f"{src_path} does not contain expected placeholder {placeholder!r}")
    url = f"https://github.com/solpbc/solstone-journal/tree/{source_commit}/core/speech-worker-helper"
    stamped = text.replace(placeholder, f"Source commit: `{source_commit}` ([pinned helper tree]({url}))", 1)
    if "UNSTAMPED" in stamped:
        fail("UNSTAMPED placeholder remained after stamping SOURCE-DIRECTIONS.md")
    if "onnxruntime_ENABLE_TELEMETRY" in stamped:
        fail("ineffective onnxruntime_ENABLE_TELEMETRY flag found in SOURCE-DIRECTIONS.md")
    return stamped.encode("utf-8")


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--repo-root", required=True, type=pathlib.Path)
    ap.add_argument("--target", required=True, choices=VALID_TARGETS)
    ap.add_argument("--source-commit", required=True)
    ap.add_argument("--sherpa-archive", required=True, type=pathlib.Path)
    ap.add_argument("--sherpa-deps-dir", required=True, type=pathlib.Path)
    ap.add_argument("--rust-std-version", required=True)
    ap.add_argument("--rust-std-dir", type=pathlib.Path, default=None)
    ap.add_argument("--zig-licenses-dir", type=pathlib.Path, default=None)
    ap.add_argument("--component-version", choices=("v1", "v2", "v3"), default="v1")
    ap.add_argument("--out-dir", required=True, type=pathlib.Path)
    args = ap.parse_args()

    repo_root = args.repo_root.resolve()
    recipe_name = "recipe.toml" if args.component_version == "v1" else f"recipe-{args.component_version}.toml"
    recipe_path = repo_root / "core/speech-worker-helper" / recipe_name
    recipe_bytes = recipe_path.read_bytes()
    recipe = tomllib.loads(recipe_bytes.decode("utf-8"))

    license_bytes = (repo_root / "LICENSE").read_bytes()
    expected_lic_sha = recipe["notices"]["license_sha256"]
    if sha256_bytes(license_bytes) != expected_lic_sha:
        fail(f"repository LICENSE sha256 mismatch: expected {expected_lic_sha}, got {sha256_bytes(license_bytes)}")

    cpp_notices = build_cpp_notices(
        recipe, args.sherpa_archive, args.sherpa_deps_dir, args.component_version
    )
    rust_notices = build_rust_notices(repo_root, args.component_version)
    rust_std_notices = build_rust_std_notices(
        repo_root, recipe, args.rust_std_version, args.rust_std_dir
    )
    source_directions = build_stamped_source_directions(
        repo_root, args.source_commit, args.component_version
    )

    written: dict[str, str] = {}

    def emit(name: str, data: bytes) -> None:
        dest = args.out_dir / name
        atomic_write_bytes(dest, data)
        written[name] = sha256_bytes(data)

    emit("LICENSE", license_bytes)
    emit("recipe.toml", recipe_bytes)
    emit("THIRD_PARTY_NOTICES.txt", cpp_notices)
    emit("RUST-NOTICES.txt", rust_notices)
    emit("RUST-STD-NOTICES.txt", rust_std_notices)
    emit("SOURCE-DIRECTIONS.md", source_directions)

    if args.target.startswith("linux-"):
        if args.zig_licenses_dir is None:
            fail(f"--zig-licenses-dir is required for Linux target {args.target}")
        linux_notices = build_linux_toolchain_notices(recipe, args.zig_licenses_dir)
        emit("LINUX-TOOLCHAIN-NOTICES.txt", linux_notices)
    else:
        if args.zig_licenses_dir is not None:
            fail(f"--zig-licenses-dir must not be supplied for non-Linux target {args.target}")

    if args.target.startswith("windows-"):
        tkey = args.target.replace("-", "_")
        tcfg = recipe["runtime"]["windows"][tkey]
        msvc_path = repo_root / tcfg["msvc_notice_path"]
        msvc_bytes = msvc_path.read_bytes()
        got_msvc = sha256_bytes(msvc_bytes)
        if got_msvc != tcfg["msvc_notice_sha256"]:
            fail(
                f"{msvc_path} sha256 mismatch against recipe.toml: "
                f"expected {tcfg['msvc_notice_sha256']}, got {got_msvc}"
            )
        emit("MSVC-NOTICE.md", msvc_bytes)

    print(
        json.dumps(
            {
                "target": args.target,
                "source_commit": args.source_commit,
                "rust_std_version": args.rust_std_version,
                "files": written,
            },
            indent=2,
            sort_keys=True,
        )
    )


if __name__ == "__main__":
    main()

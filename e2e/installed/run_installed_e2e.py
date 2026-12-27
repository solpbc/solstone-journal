#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Standing installed-candidate end-to-end verification suite for solstone-journal.

Verifies built Linux and Windows distribution artifacts (manifest/digest/archive
integrity, update-boundary metadata, dynamic locale-withholding against
tools/i18n/locales.json, and optional loopback-isolated CLI/daemon/upgrade checks).
"""

from __future__ import annotations

import argparse
import base64
import datetime as dt
import hashlib
import json
import os
import pathlib
import posixpath
import re
import shutil
import signal
import socket
import stat
import subprocess
import sys
import tarfile
import tempfile
import time
import urllib.error
import urllib.request
import zipfile
from typing import Any, Callable, Optional

SCHEMA = "solstone.installed-e2e.v1"
PLAN_SCHEMA = "solstone.installed-e2e-plan.v1"

ALL_CHECKS = (
    "package-integrity",
    "update-boundary",
    "locale-withholding",
    "cli-surface",
    "daemon-health",
    "upgrade-safety",
)

FORBIDDEN_PORTS = frozenset({5015, 7657})
TARGET_RE = re.compile(r"^(linux|windows)-[a-z0-9_]+$")
SEMVER_RE = re.compile(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$")
HEX40_RE = re.compile(r"^[0-9a-f]{40}$")
HEX64_RE = re.compile(r"^[0-9a-f]{64}$")
# Each language is served whole, and in the parts a page's views ask for.
CATALOG_ROUTES = {
    "core_catalog_routes": (
        "/static/journal-catalog/<tag>.js",
        re.compile(rb"/static/journal-catalog/([A-Za-z0-9_-]+)\.js"),
    ),
    "core_message_routes": (
        "/static/messages/<tag>/core.js",
        re.compile(rb"/static/messages/([A-Za-z0-9_-]+)/core\.js"),
    ),
}
LAUNCHER_LANG_RE = re.compile(r"language='([A-Za-z0-9_-]+)'")
BUILD_HOST_LEAK_RE = re.compile(
    r"(/var/tmp/|/home/[A-Za-z0-9._-]+/|/Users/[A-Za-z0-9._-]+/)"
)
FORBIDDEN_METADATA_URL_RE = re.compile(
    r"(https?://(127\.0\.0\.1|localhost|\[::1\]|staging-updates\.|dev-updates\.)|\bstaging-updates\.solstone\.app\b)",
    re.IGNORECASE,
)

# Verified repository-relative path prefixes mapping diffs to installed-E2E checks.
# A unit test asserts every repo path listed here exists in the repository root.
CLASSIFIER_RULES: tuple[tuple[tuple[str, ...], tuple[str, ...], str], ...] = (
    (
        (
            "packaging",
            "core/distribution",
            "core/crates/solstone-core-distribution",
            "Makefile",
        ),
        ("package-integrity", "upgrade-safety"),
        "packaging/distribution",
    ),
    (
        (
            "i18n",
            "tools/i18n",
            "core/crates/solstone-core-cli-copy",
            "core/crates/solstone-core-window-catalog",
            "core/crates/solstone-core-convey-shell",
            "core/crates/solstone-core-convey-http",
            "core/crates/solstone-core-journal-app",
            "core/build-support/convey_journal_catalog.rs",
            "core/build-support/convey_message_parts.rs",
        ),
        ("locale-withholding",),
        "i18n/catalog",
    ),
    (
        (
            "core/crates/solstone-core-update",
            "packaging/keys",
            "contracts",
        ),
        ("update-boundary",),
        "update/contracts",
    ),
    (
        (
            "core/crates/solstone-core-cli",
            "core/crates/solstone-core-journal-cli",
            "scripts/root-launchers",
            "i18n/cli",
        ),
        ("cli-surface",),
        "cli/launchers",
    ),
    (
        (
            "core/crates/solstone-core",
            "core/crates/solstone-core-journal-app",
            "tests/systemd-test",
        ),
        ("daemon-health", "upgrade-safety"),
        "daemon/lifecycle",
    ),
    (
        ("e2e/installed",),
        ALL_CHECKS,
        "installed-e2e-suite",
    ),
)

_ISOLATED_ENV_STRIP = (
    "XDG_RUNTIME_DIR",
    "DBUS_SESSION_BUS_ADDRESS",
    "SOLSTONE_CONVEY_PORT",
    "SOLSTONE_JOURNAL_SOCKET",
    "SOLSTONE_LOCAL_JOURNAL_ROOT",
    "SOLSTONE_LOCALE",
)


class PreconditionError(Exception):
    """Invalid invocation or precondition (exits 2)."""


def utc_now_iso() -> str:
    return dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def _is_regular_file(path: pathlib.Path) -> bool:
    return path.is_file() and not path.is_symlink()


def sha256_file(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def parse_semver(text: str) -> tuple[int, int, int]:
    m = SEMVER_RE.fullmatch(text.strip())
    if not m:
        raise ValueError(f"invalid semver {text!r}")
    return (int(m.group(1)), int(m.group(2)), int(m.group(3)))


def _matches_prefix(rel_path: str, prefix: str) -> bool:
    norm = rel_path.lstrip("./")
    p = prefix.rstrip("/")
    return norm == p or norm.startswith(p + "/")


def classify_changed_files(
    paths: list[str], *, include_live_baseline: bool = False
) -> tuple[list[str], dict[str, list[str]]]:
    """Map changed repo-relative paths to deterministic installed-E2E checks."""
    selected: set[str] = {"package-integrity", "update-boundary"}
    if include_live_baseline:
        selected.update(("cli-surface", "daemon-health"))
    reasons: dict[str, list[str]] = {}
    for raw in paths:
        rel = raw.strip().lstrip("./")
        if not rel:
            continue
        for prefixes, checks, label in CLASSIFIER_RULES:
            if any(_matches_prefix(rel, pref) for pref in prefixes):
                selected.update(checks)
                reasons.setdefault(label, []).append(rel)
    ordered = [c for c in ALL_CHECKS if c in selected]
    return ordered, {k: sorted(set(v)) for k, v in sorted(reasons.items())}


def git_changed_files(repo_root: pathlib.Path, changed_since: str) -> list[str]:
    if not changed_since or changed_since.startswith("-"):
        raise PreconditionError(
            f"invalid --changed-since ref {changed_since!r} (must not be empty or start with '-')"
        )
    try:
        verified = subprocess.run(
            [
                "git",
                "-C",
                str(repo_root),
                "rev-parse",
                "--verify",
                "--end-of-options",
                f"{changed_since}^{{commit}}",
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        if verified.returncode != 0:
            raise PreconditionError(
                f"invalid --changed-since ref {changed_since!r}: {verified.stderr.strip()}"
            )
        resolved_ref = verified.stdout.strip()
        mb = subprocess.run(
            ["git", "-C", str(repo_root), "merge-base", "HEAD", resolved_ref],
            capture_output=True,
            text=True,
            check=False,
        )
        if mb.returncode != 0:
            raise PreconditionError(
                f"git merge-base HEAD {changed_since!r} failed: {mb.stderr.strip()}"
            )
        base = mb.stdout.strip()
        # Diff base against working tree (committed + staged + unstaged tracked edits)
        diff = subprocess.run(
            [
                "git",
                "-C",
                str(repo_root),
                "diff",
                "--no-renames",
                "--name-only",
                base,
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        if diff.returncode != 0:
            raise PreconditionError(f"git diff {base} failed: {diff.stderr.strip()}")
        untracked = subprocess.run(
            [
                "git",
                "-C",
                str(repo_root),
                "ls-files",
                "--others",
                "--exclude-standard",
            ],
            capture_output=True,
            text=True,
            check=False,
        )
    except OSError as exc:
        raise PreconditionError(f"git unavailable for --changed-since: {exc}") from None
    out = [line.strip() for line in diff.stdout.splitlines() if line.strip()]
    if untracked.returncode == 0:
        out.extend(
            line.strip() for line in untracked.stdout.splitlines() if line.strip()
        )
    return sorted(set(out))


def _validate_target(target: str, *, platform: str, label: str) -> None:
    if not isinstance(target, str) or not TARGET_RE.fullmatch(target):
        raise ValueError(
            f"{label}: invalid target {target!r} (expected {platform}-<arch>)"
        )
    if not target.startswith(f"{platform}-"):
        raise ValueError(
            f"{label}: target {target!r} does not match --platform {platform!r}"
        )


def select_manifest(
    dist_dir: pathlib.Path, *, platform: str, target: Optional[str] = None
) -> tuple[pathlib.Path, dict[str, Any]]:
    if not dist_dir.is_dir():
        raise PreconditionError(f"--dist-dir is not a directory: {dist_dir}")
    if target is not None:
        try:
            _validate_target(target, platform=platform, label="--target")
        except ValueError as exc:
            raise PreconditionError(str(exc)) from None
    pattern = (
        f"solstone-journal-*-{target}.manifest.json"
        if target
        else f"solstone-journal-*-{platform}-*.manifest.json"
    )
    candidates = sorted(
        p
        for p in dist_dir.glob(pattern)
        if _is_regular_file(p) and not p.name.startswith("native-")
    )
    if len(candidates) != 1:
        names = [p.name for p in candidates]
        raise ValueError(
            f"expected exactly 1 manifest matching {pattern!r} in {dist_dir}, found {len(candidates)}: {names}"
        )
    mpath = candidates[0]
    try:
        doc = json.loads(mpath.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        raise ValueError(f"{mpath}: unreadable JSON: {exc}") from None
    if not isinstance(doc, dict):
        raise ValueError(f"{mpath}: manifest root must be a JSON object")
    if doc.get("product") != "solstone-journal":
        raise ValueError(f"{mpath}: unexpected product {doc.get('product')!r}")
    ver = doc.get("version")
    if not isinstance(ver, str) or not SEMVER_RE.fullmatch(ver):
        raise ValueError(f"{mpath}: invalid version {ver!r}")
    tgt = doc.get("target")
    _validate_target(tgt, platform=platform, label=str(mpath))
    if target is not None and tgt != target:
        raise ValueError(f"{mpath}: target {tgt!r} != --target {target!r}")
    files = doc.get("files")
    if not isinstance(files, dict) or not files:
        raise ValueError(f"{mpath}: missing non-empty files map")
    return mpath, doc


def _validate_archive_member_path(name: str) -> Optional[str]:
    if not name:
        return "empty archive member name"
    if "\x00" in name:
        return f"NUL byte in member name {name!r}"
    if name.startswith("/") or name.startswith("\\"):
        return f"absolute path member {name!r}"
    if re.match(r"^[A-Za-z]:", name):
        return f"drive-prefixed member {name!r}"
    parts = re.split(r"[/\\]", name)
    if ".." in parts:
        return f"parent-traversal member {name!r}"
    return None


def _ancestors(norm_path: str) -> list[str]:
    parts = [p for p in norm_path.split("/") if p and p != "."]
    out: list[str] = []
    for i in range(1, len(parts)):
        out.append("/".join(parts[:i]))
    return out


def _matches_rel_suffix(norm_path: str, suffix: str) -> bool:
    return norm_path == suffix or norm_path.endswith("/" + suffix)


def _inspect_linux_tar(tar_path: pathlib.Path) -> tuple[list[str], dict[str, Any]]:
    errors: list[str] = []
    member_names: list[str] = []
    seen_symlinks: set[str] = set()
    has_launcher = False
    has_core = False
    try:
        with tarfile.open(tar_path, "r:gz") as tf:
            for member in tf.getmembers():
                name = member.name
                member_names.append(name)
                bad = _validate_archive_member_path(name)
                if bad:
                    errors.append(bad)
                    continue
                if member.islnk():
                    errors.append(
                        f"hardlink member refused: {name!r} -> {member.linkname!r}"
                    )
                    continue
                if member.isdev() or member.isfifo():
                    errors.append(f"device/FIFO member refused: {name!r}")
                    continue
                if not (member.isfile() or member.isdir() or member.issym()):
                    errors.append(
                        f"unsupported tar member type {member.type!r} refused: {name!r}"
                    )
                    continue
                norm = posixpath.normpath(name)
                for anc in _ancestors(norm):
                    if anc in seen_symlinks:
                        errors.append(
                            f"member traverses earlier symlink {anc!r}: {name!r}"
                        )
                        break
                if member.issym():
                    link = member.linkname
                    if (
                        not link
                        or "\x00" in link
                        or "\\" in link
                        or link.startswith("/")
                        or re.match(r"^[A-Za-z]:", link)
                    ):
                        errors.append(f"unsafe symlink refused: {name!r} -> {link!r}")
                    else:
                        parent = posixpath.dirname(norm)
                        resolved = posixpath.normpath(posixpath.join(parent, link))
                        if resolved == ".." or resolved.startswith("../"):
                            errors.append(
                                f"escaping symlink refused: {name!r} -> {link!r}"
                            )
                    seen_symlinks.add(norm)
                elif member.isfile():
                    if _matches_rel_suffix(norm, "bin/solstone"):
                        has_launcher = True
                    if _matches_rel_suffix(norm, "bin/solstone-core"):
                        has_core = True
    except (tarfile.TarError, OSError) as exc:
        errors.append(f"unreadable tar.gz {tar_path.name}: {exc}")
    if not errors:
        if not has_launcher:
            errors.append(f"{tar_path.name}: missing regular file bin/solstone")
        if not has_core:
            errors.append(f"{tar_path.name}: missing regular file bin/solstone-core")
    return errors, {
        "tar_members": len(member_names),
        "has_launcher": has_launcher,
        "has_core": has_core,
    }


def _inspect_linux_deb(
    deb_path: pathlib.Path, expected_version: str
) -> tuple[list[str], dict[str, Any]]:
    dpkg_deb = shutil.which("dpkg-deb")
    if not dpkg_deb:
        return [], {"deb_inspected": False, "reason": "dpkg-deb not on PATH"}
    errors: list[str] = []
    meta = subprocess.run(
        [dpkg_deb, "-f", str(deb_path), "Package", "Version"],
        capture_output=True,
        text=True,
        check=False,
    )
    if meta.returncode != 0:
        return [f"dpkg-deb -f failed on {deb_path.name}: {meta.stderr.strip()}"], {}
    fields: dict[str, str] = {}
    for line in meta.stdout.splitlines():
        if ":" in line:
            k, v = line.split(":", 1)
            fields[k.strip()] = v.strip()
    if fields.get("Package") != "solstone-journal":
        errors.append(
            f"{deb_path.name}: Package={fields.get('Package')!r}, expected 'solstone-journal'"
        )
    deb_ver = fields.get("Version", "")
    if not (deb_ver == expected_version or deb_ver.startswith(expected_version + "-")):
        errors.append(
            f"{deb_path.name}: Version={deb_ver!r} does not match {expected_version!r}"
        )
    contents = subprocess.run(
        [dpkg_deb, "-c", str(deb_path)],
        capture_output=True,
        text=True,
        check=False,
    )
    if contents.returncode != 0:
        errors.append(
            f"dpkg-deb -c failed on {deb_path.name}: {contents.stderr.strip()}"
        )
    else:
        for line in contents.stdout.splitlines():
            if BUILD_HOST_LEAK_RE.search(line):
                errors.append(f"{deb_path.name}: build-host path leak in member: {line}")
                break
    return errors, {"deb_inspected": True, "deb_version": deb_ver}


def _inspect_windows_nupkg(nupkg_path: pathlib.Path) -> tuple[list[str], dict[str, Any]]:
    errors: list[str] = []
    has_core_exe = False
    member_count = 0
    try:
        with zipfile.ZipFile(nupkg_path, "r") as zf:
            infos = zf.infolist()
            member_count = len(infos)
            for info in infos:
                name = info.filename
                bad = _validate_archive_member_path(name)
                if bad:
                    errors.append(bad)
                    continue
                unix_mode = info.external_attr >> 16
                if unix_mode and (
                    stat.S_ISLNK(unix_mode)
                    or stat.S_ISFIFO(unix_mode)
                    or stat.S_ISCHR(unix_mode)
                    or stat.S_ISBLK(unix_mode)
                    or stat.S_ISSOCK(unix_mode)
                ):
                    errors.append(
                        f"special/symlink zip member refused: {name!r} (mode={oct(unix_mode)})"
                    )
                    continue
                if not info.is_dir():
                    norm = posixpath.normpath(name.replace("\\", "/")).lower()
                    if _matches_rel_suffix(norm, "bin/solstone-core.exe"):
                        has_core_exe = True
    except (zipfile.BadZipFile, OSError) as exc:
        errors.append(f"unreadable nupkg {nupkg_path.name}: {exc}")
    if not errors and not has_core_exe:
        errors.append(f"{nupkg_path.name}: missing regular file bin/solstone-core.exe")
    return errors, {"nupkg_members": member_count, "has_core_exe": has_core_exe}


def _parse_release_kv(path: pathlib.Path) -> dict[str, str]:
    kv: dict[str, str] = {}
    for line in path.read_text(encoding="utf-8", errors="strict").splitlines():
        s = line.strip()
        if not s or s.startswith("#"):
            continue
        if "=" not in s:
            raise ValueError(f"{path.name}: malformed key=value line {s!r}")
        k, v = s.split("=", 1)
        kv[k.strip()] = v.strip()
    return kv


def _expected_nupkg_name(version: str, target: str) -> str:
    if target == "windows-aarch64":
        return f"SolstoneJournal-{version}-win-arm64-full.nupkg"
    return f"SolstoneJournal-{version}-full.nupkg"


def check_package_integrity(
    *,
    dist_dir: pathlib.Path,
    platform: str,
    manifest_path: pathlib.Path,
    manifest: dict[str, Any],
    expect_version: Optional[str],
    expect_commit: Optional[str],
) -> tuple[str, dict[str, Any]]:
    errors: list[str] = []
    details: dict[str, Any] = {
        "manifest": manifest_path.name,
        "version": manifest["version"],
        "target": manifest["target"],
    }
    version = manifest["version"]
    target = manifest["target"]
    files: dict[str, str] = manifest["files"]

    if expect_version is not None and version != expect_version:
        errors.append(
            f"manifest version {version!r} != --expect-version {expect_version!r}"
        )

    verified_files = 0
    for fname, expected_sha in files.items():
        if "/" in fname or "\\" in fname or fname in (".", ".."):
            errors.append(f"unsafe filename in manifest: {fname!r}")
            continue
        if not isinstance(expected_sha, str) or not HEX64_RE.fullmatch(expected_sha):
            errors.append(f"malformed sha256 for {fname!r}: {expected_sha!r}")
            continue
        fpath = dist_dir / fname
        if not _is_regular_file(fpath):
            errors.append(f"listed artifact missing or symlink: {fname}")
            continue
        actual_sha = sha256_file(fpath)
        if actual_sha != expected_sha:
            errors.append(
                f"{fname}: sha256 mismatch (disk={actual_sha}, manifest={expected_sha})"
            )
            continue
        verified_files += 1

    details["verified_files"] = verified_files

    sha_file_name = f"solstone-journal-{version}-{target}.sha256"
    sha_path = dist_dir / sha_file_name
    if sha_file_name not in files or not _is_regular_file(sha_path):
        errors.append(f"missing or symlinked checksum sidecar {sha_file_name!r}")
    else:
        try:
            sha_lines = sha_path.read_text(encoding="utf-8", errors="strict").splitlines()
        except (OSError, ValueError) as exc:
            errors.append(f"{sha_file_name}: unreadable UTF-8 text: {exc}")
        else:
            seen_in_sha: set[str] = set()
            for line_no, raw in enumerate(sha_lines, start=1):
                line = raw.strip()
                if not line:
                    continue
                parts = line.split()
                if len(parts) != 2:
                    errors.append(f"{sha_file_name}:{line_no}: malformed line {line!r}")
                    continue
                digest, ref_name = parts[0].lower(), parts[1].lstrip("*")
                if not HEX64_RE.fullmatch(digest):
                    errors.append(f"{sha_file_name}:{line_no}: invalid digest {digest!r}")
                    continue
                if ref_name not in files:
                    errors.append(
                        f"{sha_file_name}:{line_no}: lists {ref_name!r} absent from manifest"
                    )
                elif files[ref_name] != digest:
                    errors.append(
                        f"{sha_file_name}:{line_no}: digest for {ref_name!r} disagrees with manifest"
                    )
                else:
                    seen_in_sha.add(ref_name)
            expected_in_sha = set(files) - {sha_file_name}
            missing_from_sha = sorted(expected_in_sha - seen_in_sha)
            if not seen_in_sha or missing_from_sha:
                errors.append(
                    f"{sha_file_name}: incomplete checksum coverage, missing {missing_from_sha}"
                )

    if platform == "linux":
        tar_name = f"solstone-journal-{version}-{target}.tar.gz"
        tar_path = dist_dir / tar_name
        if tar_name not in files or not _is_regular_file(tar_path):
            errors.append(f"manifest missing or symlinked tarball {tar_name!r}")
        else:
            tar_errs, tar_info = _inspect_linux_tar(tar_path)
            errors.extend(tar_errs)
            details.update(tar_info)
        deb_name = f"solstone-journal-{version}-{target}.deb"
        deb_path = dist_dir / deb_name
        if deb_name in files and _is_regular_file(deb_path):
            deb_errs, deb_info = _inspect_linux_deb(deb_path, version)
            errors.extend(deb_errs)
            details.update(deb_info)
        rel_name = f"solstone-journal-{version}-{target}.release"
        rel_path = dist_dir / rel_name
        if rel_name in files and _is_regular_file(rel_path):
            try:
                kv = _parse_release_kv(rel_path)
                details["commit"] = kv.get("commit")
                if expect_commit is not None and kv.get("commit") != expect_commit:
                    errors.append(
                        f"{rel_name}: commit {kv.get('commit')!r} != --expect-commit {expect_commit!r}"
                    )
            except (OSError, ValueError) as exc:
                errors.append(str(exc))
    else:
        nupkg_name = _expected_nupkg_name(version, target)
        nupkg_path = dist_dir / nupkg_name
        if nupkg_name not in files or not _is_regular_file(nupkg_path):
            errors.append(f"manifest missing or symlinked nupkg {nupkg_name!r}")
        else:
            win_errs, win_info = _inspect_windows_nupkg(nupkg_path)
            errors.extend(win_errs)
            details.update(win_info)

    if errors:
        details["errors"] = errors
        return "FAIL", details
    return "PASS", details


def check_update_boundary(
    *,
    repo_root: pathlib.Path,
    dist_dir: pathlib.Path,
    platform: str,
    manifest: dict[str, Any],
    expect_commit: Optional[str],
) -> tuple[str, dict[str, Any]]:
    errors: list[str] = []
    details: dict[str, Any] = {}
    version = manifest["version"]
    target = manifest["target"]
    files: dict[str, str] = manifest["files"]

    pub_path = repo_root / "packaging/keys/solstone-journal-release.pub"
    if not _is_regular_file(pub_path):
        errors.append(f"missing release signing public key: {pub_path}")
    else:
        try:
            lines = [
                ln.strip()
                for ln in pub_path.read_text(encoding="utf-8").splitlines()
                if ln.strip()
            ]
        except (OSError, ValueError) as exc:
            errors.append(f"{pub_path}: unreadable public key: {exc}")
        else:
            if len(lines) != 2 or not lines[0].startswith("untrusted comment:"):
                errors.append(
                    f"{pub_path}: invalid minisign public key header/line count"
                )
            else:
                try:
                    raw_key = base64.b64decode(lines[1], validate=True)
                except (ValueError, base64.binascii.Error) as exc:
                    errors.append(f"{pub_path}: invalid base64 payload: {exc}")
                else:
                    if len(raw_key) != 42 or raw_key[:2] != b"Ed":
                        errors.append(
                            f"{pub_path}: decoded minisign key must be 42 bytes starting with b'Ed', "
                            f"got len={len(raw_key)} prefix={raw_key[:2]!r}"
                        )
                    else:
                        details["release_pubkey_sha256"] = hashlib.sha256(
                            raw_key
                        ).hexdigest()

    sha_name = f"solstone-journal-{version}-{target}.sha256"
    sha_path = dist_dir / sha_name
    if sha_name in files and _is_regular_file(sha_path):
        sha_text = sha_path.read_text(encoding="utf-8", errors="replace")
        if BUILD_HOST_LEAK_RE.search(sha_text) or FORBIDDEN_METADATA_URL_RE.search(
            sha_text
        ):
            errors.append(f"{sha_name}: forbidden build-host path or dev/staging URL")

    if platform == "linux":
        rel_name = f"solstone-journal-{version}-{target}.release"
        rel_path = dist_dir / rel_name
        if rel_name not in files or not _is_regular_file(rel_path):
            errors.append(f"missing or symlinked Linux release metadata file {rel_name!r}")
        else:
            rel_text = rel_path.read_text(encoding="utf-8", errors="replace")
            if BUILD_HOST_LEAK_RE.search(rel_text) or FORBIDDEN_METADATA_URL_RE.search(
                rel_text
            ):
                errors.append(
                    f"{rel_name}: forbidden build-host path or dev/staging URL"
                )
            try:
                kv = _parse_release_kv(rel_path)
            except (OSError, ValueError) as exc:
                errors.append(str(exc))
            else:
                if kv.get("product") != "solstone-journal":
                    errors.append(
                        f"{rel_name}: product={kv.get('product')!r}, expected 'solstone-journal'"
                    )
                if kv.get("version") != version:
                    errors.append(
                        f"{rel_name}: version={kv.get('version')!r} != manifest {version!r}"
                    )
                if kv.get("target") != target:
                    errors.append(
                        f"{rel_name}: target={kv.get('target')!r} != manifest {target!r}"
                    )
                rel_commit = kv.get("commit", "")
                if not HEX40_RE.fullmatch(rel_commit):
                    errors.append(f"{rel_name}: malformed commit {rel_commit!r}")
                elif expect_commit is not None and rel_commit != expect_commit:
                    errors.append(
                        f"{rel_name}: commit {rel_commit!r} != --expect-commit {expect_commit!r}"
                    )
                if not kv.get("upgrade_epoch"):
                    errors.append(f"{rel_name}: missing upgrade_epoch")
                bs_name = kv.get("bootstrap_filename", "")
                if (
                    not bs_name
                    or "/" in bs_name
                    or "\\" in bs_name
                    or bs_name in (".", "..")
                    or bs_name not in files
                ):
                    errors.append(
                        f"{rel_name}: unsafe or missing bootstrap_filename {bs_name!r}"
                    )
                else:
                    bs_path = dist_dir / bs_name
                    if not _is_regular_file(bs_path):
                        errors.append(
                            f"{rel_name}: bootstrap_filename {bs_name!r} missing or symlinked on disk"
                        )
                    else:
                        bs_text = bs_path.read_text(encoding="utf-8", errors="replace")
                        if not re.search(
                            r"^ORIGIN_HOST=updates\.solstone\.app\s*$", bs_text, re.M
                        ):
                            errors.append(
                                f"{bs_name}: missing default ORIGIN_HOST=updates.solstone.app"
                            )
                        if re.search(
                            r"^ORIGIN_HOST=.*(staging-updates|localhost|127\.0\.0\.1)",
                            bs_text,
                            re.M | re.I,
                        ):
                            errors.append(
                                f"{bs_name}: non-production default ORIGIN_HOST"
                            )
                        if BUILD_HOST_LEAK_RE.search(bs_text):
                            errors.append(f"{bs_name}: build-host path leak detected")
                details["commit"] = rel_commit
                details["upgrade_epoch"] = kv.get("upgrade_epoch")
    else:
        setup_name = f"solstone-journal-{version}-{target}-setup.exe"
        nupkg_name = _expected_nupkg_name(version, target)
        for req in (setup_name, nupkg_name, sha_name):
            if req not in files:
                errors.append(f"Windows manifest missing expected entry {req!r}")
        details["windows_entries"] = [setup_name, nupkg_name, sha_name]

    if errors:
        details["errors"] = errors
        return "FAIL", details
    return "PASS", details


def load_locale_policy(repo_root: pathlib.Path) -> dict[str, list[str]]:
    locales_path = repo_root / "tools/i18n/locales.json"
    doc = json.loads(locales_path.read_text(encoding="utf-8"))
    if not isinstance(doc, dict) or not isinstance(doc.get("locales"), list):
        raise ValueError(f"{locales_path}: expected object with 'locales' list")
    released_ordinary: list[str] = []
    withheld_ordinary: list[str] = []
    non_shipped_all: list[str] = []
    for entry in doc["locales"]:
        if not isinstance(entry, dict):
            continue
        tag = entry.get("tag")
        if not isinstance(tag, str) or not tag:
            continue
        purpose = entry.get("purpose")
        prod = entry.get("production")
        is_synthetic = tag.startswith("en-x-")
        if purpose == "ordinary" and not is_synthetic:
            if prod == "released":
                released_ordinary.append(tag)
            elif prod == "withheld" and tag != "en":
                withheld_ordinary.append(tag)
                non_shipped_all.append(tag)
        else:
            non_shipped_all.append(tag)
    return {
        "released_ordinary": sorted(set(released_ordinary)),
        "withheld_ordinary": sorted(set(withheld_ordinary)),
        "non_shipped_all": sorted(set(non_shipped_all)),
    }


def _all_en_us_values(repo_root: pathlib.Path) -> set[str]:
    vals: set[str] = set()
    for p in sorted(repo_root.glob("i18n/*/source/en-US.ftl")):
        if not p.is_file():
            continue
        for line in p.read_text(encoding="utf-8", errors="replace").splitlines():
            m = re.match(r"^([a-z][\w.-]*) = (.+)$", line)
            if m:
                vals.add(m.group(2).strip())
    return vals


def _extract_en_us_needles(repo_root: pathlib.Path) -> list[str]:
    vals: set[str] = set()
    for rel in (
        "i18n/windows-app/source/en-US.ftl",
        "i18n/catalog/source/en-US.ftl",
        "i18n/cli/source/en-US.ftl",
    ):
        p = repo_root / rel
        if not p.is_file():
            continue
        for line in p.read_text(encoding="utf-8", errors="replace").splitlines():
            m = re.match(r"^([a-z][\w.-]*) = (.+)$", line)
            if not m:
                continue
            v = m.group(2).strip()
            if "{" not in v and len(v) >= 18 and " " in v:
                vals.add(v)
        if vals and rel == "i18n/windows-app/source/en-US.ftl":
            break
    return sorted(vals)[:40]


def _is_distinctive_needle(v: str) -> bool:
    if "{" in v:
        return False
    if v.isascii():
        return len(v) >= 18 and " " in v
    # Non-ASCII scripts (e.g. CJK, Thai, Burmese) may omit ASCII spaces.
    return len(v) >= 8


def _extract_withheld_needles(
    repo_root: pathlib.Path, tag: str, en_all_values: set[str]
) -> list[str]:
    vals: set[str] = set()
    files = list(repo_root.glob(f"i18n/**/translations/{tag}/*.ftl")) + list(
        repo_root.glob(f"i18n/**/translations/{tag}.ftl")
    )
    en_joined = "\n".join(en_all_values)
    for p in sorted(set(files)):
        for line in p.read_text(encoding="utf-8", errors="replace").splitlines():
            m = re.match(r"^([a-z][\w.-]*) = (.+)$", line)
            if not m:
                continue
            v = m.group(2).strip()
            if _is_distinctive_needle(v) and v not in en_all_values and v not in en_joined:
                vals.add(v)
    return sorted(vals)[:40]


def _read_archive_member_bytes(
    *,
    dist_dir: pathlib.Path,
    platform: str,
    manifest: dict[str, Any],
) -> dict[str, bytes]:
    """Read only the small target binaries/scripts needed for locale inspection in-stream."""
    version = manifest["version"]
    target = manifest["target"]
    blobs: dict[str, bytes] = {}
    if platform == "linux":
        tar_path = dist_dir / f"solstone-journal-{version}-{target}.tar.gz"
        if not _is_regular_file(tar_path):
            raise OSError(f"tarball missing or symlinked: {tar_path}")
        with tarfile.open(tar_path, "r:gz") as tf:
            for member in tf.getmembers():
                if not member.isfile():
                    continue
                norm = posixpath.normpath(member.name)
                if _matches_rel_suffix(norm, "bin/solstone-core"):
                    fh = tf.extractfile(member)
                    if fh is not None:
                        blobs["core"] = fh.read()
                elif _matches_rel_suffix(norm, "bin/solstone"):
                    fh = tf.extractfile(member)
                    if fh is not None:
                        blobs["launcher"] = fh.read()
    else:
        nupkg_path = dist_dir / _expected_nupkg_name(version, target)
        if not _is_regular_file(nupkg_path):
            raise OSError(f"nupkg missing or symlinked: {nupkg_path}")
        with zipfile.ZipFile(nupkg_path, "r") as zf:
            for info in zf.infolist():
                if info.is_dir():
                    continue
                norm = posixpath.normpath(info.filename.replace("\\", "/")).lower()
                if _matches_rel_suffix(norm, "bin/solstone-core.exe"):
                    blobs["core"] = zf.read(info)
                elif _matches_rel_suffix(norm, "bin/journal-app.exe"):
                    blobs["journal_app"] = zf.read(info)
    return blobs


def check_locale_withholding(
    *,
    repo_root: pathlib.Path,
    dist_dir: pathlib.Path,
    platform: str,
    manifest: dict[str, Any],
) -> tuple[str, dict[str, Any]]:
    errors: list[str] = []
    try:
        policy = load_locale_policy(repo_root)
    except (OSError, ValueError) as exc:
        return "FAIL", {"errors": [f"unreadable tools/i18n/locales.json: {exc}"]}

    expected_released = policy["released_ordinary"]
    withheld_ordinary = policy["withheld_ordinary"]
    details: dict[str, Any] = {
        "expected_released": expected_released,
        "withheld_ordinary": withheld_ordinary,
    }
    if "en-US" not in expected_released:
        return "FAIL", {
            **details,
            "errors": ["tools/i18n/locales.json missing released en-US"],
        }

    try:
        blobs = _read_archive_member_bytes(
            dist_dir=dist_dir, platform=platform, manifest=manifest
        )
    except (OSError, tarfile.TarError, zipfile.BadZipFile) as exc:
        return "FAIL", {**details, "errors": [f"failed reading payload binaries: {exc}"]}

    core_bytes = blobs.get("core")
    if core_bytes is None:
        return "FAIL", {**details, "errors": ["core binary missing from payload"]}

    for detail, (route, pattern) in CATALOG_ROUTES.items():
        found_routes = sorted(
            {m.group(1).decode("ascii") for m in pattern.finditer(core_bytes)}
        )
        details[detail] = found_routes
        missing_routes = sorted(set(expected_released) - set(found_routes))
        extra_routes = sorted(set(found_routes) - set(expected_released))
        if missing_routes:
            errors.append(f"core binary missing shipped {route} routes: {missing_routes}")
        if extra_routes:
            errors.append(
                f"core binary exposes unexpected/withheld {route} routes: {extra_routes}"
            )

    if platform == "linux":
        launcher_bytes = blobs.get("launcher")
        if launcher_bytes is None:
            errors.append("Linux launcher bin/solstone missing from payload")
        else:
            ltext = launcher_bytes.decode("utf-8", errors="replace")
            launcher_tags = sorted(set(LAUNCHER_LANG_RE.findall(ltext)))
            details["launcher_locales"] = launcher_tags
            missing_launcher = sorted(set(expected_released) - set(launcher_tags))
            extra_launcher = sorted(set(launcher_tags) - set(expected_released))
            if missing_launcher:
                errors.append(
                    f"Linux launcher bin/solstone missing released locales: {missing_launcher}"
                )
            if extra_launcher:
                errors.append(
                    f"Linux launcher bin/solstone exposes unexpected/withheld locales: {extra_launcher}"
                )
    else:
        japp_bytes = blobs.get("journal_app")
        details["windows_journal_app_present"] = japp_bytes is not None
        if japp_bytes is not None:
            en_needles = _extract_en_us_needles(repo_root)
            en_hits = [n for n in en_needles if n.encode("utf-8") in japp_bytes]
            details["windows_journal_app_en_hits"] = len(en_hits)
            if en_needles and not en_hits:
                errors.append(
                    "Windows journal-app.exe failed en-US plaintext positive control (0 hits)"
                )
            en_all_values = _all_en_us_values(repo_root)
            leaked_win: dict[str, int] = {}
            for tag in policy["non_shipped_all"]:
                w_needles = _extract_withheld_needles(repo_root, tag, en_all_values)
                hits = [n for n in w_needles if n.encode("utf-8") in japp_bytes]
                if hits:
                    leaked_win[tag] = len(hits)
            if leaked_win:
                errors.append(
                    f"Windows journal-app.exe leaked withheld/non-shipped locale strings: {leaked_win}"
                )

    if errors:
        details["errors"] = errors
        return "FAIL", details
    return "PASS", details


def _safe_extract_linux_tar(tar_path: pathlib.Path, dest: pathlib.Path) -> pathlib.Path:
    if not _is_regular_file(tar_path):
        raise ValueError(f"tarball missing or symlinked: {tar_path}")
    tar_errs, _ = _inspect_linux_tar(tar_path)
    if tar_errs:
        raise ValueError(f"refusing unsafe tar extraction: {tar_errs}")
    with tarfile.open(tar_path, "r:gz") as tf:
        if sys.version_info >= (3, 12):
            tf.extractall(dest, filter="data")
        else:
            tf.extractall(dest)
    for candidate in (dest / "bin", *dest.glob("*/bin")):
        if candidate.is_dir() and (
            _is_regular_file(candidate / "solstone-core")
            or _is_regular_file(candidate / "solstone")
        ):
            return candidate
    raise ValueError(f"extracted {tar_path.name} contains no bin/ directory")


def _alloc_ephemeral_port(exclude: set[int]) -> int:
    for _ in range(32):
        with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
            s.bind(("127.0.0.1", 0))
            port = int(s.getsockname()[1])
            if port not in FORBIDDEN_PORTS and port not in exclude:
                return port
    raise RuntimeError("could not allocate safe ephemeral loopback port")


def _isolated_env(home_dir: pathlib.Path, journal_dir: pathlib.Path) -> dict[str, str]:
    env = {k: v for k, v in os.environ.items() if k not in _ISOLATED_ENV_STRIP}
    xdg = home_dir / ".xdg"
    env["HOME"] = str(home_dir)
    env["XDG_CONFIG_HOME"] = str(xdg / "config")
    env["XDG_DATA_HOME"] = str(xdg / "data")
    env["XDG_STATE_HOME"] = str(xdg / "state")
    env["XDG_CACHE_HOME"] = str(xdg / "cache")
    env["SOLSTONE_JOURNAL"] = str(journal_dir)
    env["NO_PROXY"] = "*"
    env["no_proxy"] = "*"
    env["HTTP_PROXY"] = "http://127.0.0.1:9"
    env["HTTPS_PROXY"] = "http://127.0.0.1:9"
    env["SOLSTONE_NO_SPL"] = "1"
    return env


def check_cli_surface(
    *,
    bin_dir: Optional[pathlib.Path],
    expected_version: str,
    require_live: bool,
) -> tuple[str, dict[str, Any]]:
    if bin_dir is None:
        if require_live:
            return "FAIL", {
                "errors": ["--require-live set but no host binary dir available"]
            }
        return "SKIP", {"reason": "no host-runnable binary dir supplied"}
    launcher = bin_dir / "solstone"
    core = bin_dir / "solstone-core"
    if not launcher.is_file() and not core.is_file():
        return "FAIL", {"errors": [f"no solstone or solstone-core found in {bin_dir}"]}

    errors: list[str] = []
    ran: list[dict[str, Any]] = []
    with tempfile.TemporaryDirectory(prefix="solstone-e2e-cli-") as td:
        root = pathlib.Path(td)
        home_dir = root / "home"
        journal_dir = root / "journal"
        home_dir.mkdir()
        journal_dir.mkdir()
        env = _isolated_env(home_dir, journal_dir)

        commands: list[tuple[list[str], bool]] = []
        if launcher.is_file():
            commands.append(([str(launcher), "--version"], True))
            commands.append(([str(launcher), "--help"], False))
        if core.is_file():
            commands.append(([str(core), "--version"], True))
            commands.append(([str(core), "doctor", "--help"], False))
            commands.append(([str(core), "supervisor", "--help"], False))

        for argv, check_ver in commands:
            try:
                proc = subprocess.run(
                    argv,
                    env=env,
                    stdin=subprocess.DEVNULL,
                    capture_output=True,
                    text=True,
                    timeout=30,
                    check=False,
                )
            except (OSError, subprocess.SubprocessError) as exc:
                errors.append(f"{argv}: {exc}")
                continue
            combined = (proc.stdout + "\n" + proc.stderr).strip()
            ran.append({"argv": argv, "exit_code": proc.returncode})
            if proc.returncode != 0:
                errors.append(
                    f"{' '.join(argv)} exited {proc.returncode}: {combined[:300]}"
                )
            elif check_ver and expected_version not in combined:
                errors.append(
                    f"{' '.join(argv)} output {combined!r} missing expected version {expected_version!r}"
                )
    details: dict[str, Any] = {"commands": ran}
    if errors:
        details["errors"] = errors
        return "FAIL", details
    return "PASS", details


def _http_status(url: str, timeout: float = 2.0) -> Optional[int]:
    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}))
    try:
        with opener.open(url, timeout=timeout) as resp:
            return int(resp.status)
    except urllib.error.HTTPError as exc:
        return int(exc.code)
    except (OSError, urllib.error.URLError):
        return None


def _pick_withheld_probe_tag(repo_root: pathlib.Path) -> str:
    try:
        policy = load_locale_policy(repo_root)
    except (OSError, ValueError):
        return "ar-XB"
    if policy["withheld_ordinary"]:
        return policy["withheld_ordinary"][0]
    if policy["non_shipped_all"]:
        return policy["non_shipped_all"][0]
    return "ar-XB"


def _kill_process_group(proc: subprocess.Popen[bytes]) -> None:
    """Terminate and reap the supervisor plus any child services in its process group."""
    if os.name == "posix":
        try:
            os.killpg(proc.pid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            pass
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        try:
            proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            pass
        drain_deadline = time.monotonic() + 2.0
        while time.monotonic() < drain_deadline:
            try:
                os.killpg(proc.pid, 0)
            except ProcessLookupError:
                break
            time.sleep(0.02)
    else:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait(timeout=5)


def _bind_isolated_installation(
    *,
    bin_dir: pathlib.Path,
    home_dir: pathlib.Path,
    journal_dir: pathlib.Path,
    port: int,
    accept_existing: bool = False,
    timeout_s: float = 60.0,
) -> tuple[list[str], dict[str, Any]]:
    """Bind the extracted installation to an isolated temp HOME via `solstone journal setup`."""
    if port in FORBIDDEN_PORTS:
        raise PreconditionError(f"unsafe setup port: port={port}")
    launcher = bin_dir / "solstone"
    if not _is_regular_file(launcher):
        return [f"solstone launcher missing or symlinked in {bin_dir}"], {}
    env = _isolated_env(home_dir, journal_dir)
    # Prepend extracted bin_dir and strip relative segments so setup's PATH guard
    # resolves this candidate even on hosts with an existing solstone on PATH.
    abs_path_entries = [
        entry
        for entry in env.get("PATH", "").split(os.pathsep)
        if entry and os.path.isabs(entry)
    ]
    env["PATH"] = os.pathsep.join([str(bin_dir.resolve()), *abs_path_entries])
    argv = [
        str(launcher),
        "journal",
        "setup",
        "--journal",
        str(journal_dir),
        "--port",
        str(port),
        "-y",
        "--skip-models",
        "--skip-brain",
        "--skip-skills",
        "--skip-service",
        "--skip-wrapper",
        "--skip-path",
    ]
    if accept_existing:
        argv.append("--accept-existing-journal")
    details: dict[str, Any] = {"argv": argv}
    stdout_log = home_dir / f"setup-{port}-{'rebind' if accept_existing else 'fresh'}.stdout.log"
    stderr_log = home_dir / f"setup-{port}-{'rebind' if accept_existing else 'fresh'}.stderr.log"
    errors: list[str] = []
    with stdout_log.open("wb") as out_fh, stderr_log.open("wb") as err_fh:
        try:
            proc = subprocess.Popen(
                argv,
                env=env,
                stdin=subprocess.DEVNULL,
                stdout=out_fh,
                stderr=err_fh,
                start_new_session=(os.name == "posix"),
            )
        except OSError as exc:
            return [f"failed launching solstone journal setup: {exc}"], details
        try:
            rc = proc.wait(timeout=timeout_s)
            details["exit_code"] = rc
            if rc != 0:
                errors.append(
                    f"solstone journal setup exited {rc} (accept_existing={accept_existing})"
                )
        except subprocess.TimeoutExpired:
            details["exit_code"] = None
            errors.append(
                f"solstone journal setup timed out after {timeout_s}s (accept_existing={accept_existing})"
            )
        finally:
            _kill_process_group(proc)
    if errors:
        for key, log_path in (("stdout_tail", stdout_log), ("stderr_tail", stderr_log)):
            if log_path.is_file():
                tail_text = log_path.read_text(encoding="utf-8", errors="replace")[-1000:]
                if tail_text.strip():
                    details[key] = tail_text
    return errors, details


def _extract_processes(extract: pathlib.Path) -> list[str]:
    result = []
    for pid in os.listdir("/proc"):
        if not pid.isdigit():
            continue
        try:
            exe = pathlib.Path(os.readlink(f"/proc/{pid}/exe"))
        except (FileNotFoundError, ProcessLookupError, PermissionError):
            continue
        if exe.is_relative_to(extract):
            result.append(f"{pid} {exe.name}")
    return result


def _run_supervisor_cycle(
    *,
    core_bin: pathlib.Path,
    extract: Optional[pathlib.Path] = None,
    home_dir: pathlib.Path,
    journal_dir: pathlib.Path,
    port: int,
    direct_port: int,
    probe_catalog: bool,
    withheld_probe_tag: str = "ar-XB",
    timeout_s: float = 30.0,
) -> tuple[list[str], dict[str, Any]]:
    if port in FORBIDDEN_PORTS or direct_port in FORBIDDEN_PORTS or port == direct_port:
        raise PreconditionError(
            f"unsafe supervisor ports: port={port}, direct_port={direct_port}"
        )
    env = _isolated_env(home_dir, journal_dir)
    argv = [
        str(core_bin),
        "supervisor",
        "--journal",
        str(journal_dir),
        "--direct-port",
        str(direct_port),
        "--no-spl",
        "--no-daily",
        "--no-cortex",
        "--no-schedule",
        str(port),
    ]
    errors: list[str] = []
    details: dict[str, Any] = {
        "port": port,
        "direct_port": direct_port,
        "argv": argv,
    }
    stdout_log = home_dir / f"supervisor-{port}.stdout.log"
    stderr_log = home_dir / f"supervisor-{port}.stderr.log"
    with stdout_log.open("wb") as out_fh, stderr_log.open("wb") as err_fh:
        proc = subprocess.Popen(
            argv,
            env=env,
            stdin=subprocess.DEVNULL,
            stdout=out_fh,
            stderr=err_fh,
            start_new_session=(os.name == "posix"),
        )
        try:
            deadline = time.monotonic() + timeout_s
            root_status: Optional[int] = None
            while time.monotonic() < deadline:
                if proc.poll() is not None:
                    break
                status = _http_status(f"http://127.0.0.1:{port}/")
                if status is not None:
                    root_status = status
                    if status != 503:
                        break
                time.sleep(0.25)
            details["root_http_status"] = root_status
            if root_status is None:
                errors.append(
                    f"supervisor did not answer on http://127.0.0.1:{port}/ within {timeout_s}s "
                    f"(poll={proc.poll()})"
                )
            elif not (200 <= root_status < 400):
                errors.append(
                    f"supervisor root http://127.0.0.1:{port}/ returned HTTP {root_status}, expected 2xx/3xx"
                )
            elif probe_catalog:
                en_code = _http_status(
                    f"http://127.0.0.1:{port}/static/journal-catalog/en-US.js"
                )
                withheld_code = _http_status(
                    f"http://127.0.0.1:{port}/static/journal-catalog/{withheld_probe_tag}.js"
                )
                details["catalog_en_us_status"] = en_code
                details["catalog_withheld_probe_tag"] = withheld_probe_tag
                details["catalog_withheld_probe_status"] = withheld_code
                if en_code != 200:
                    errors.append(
                        f"live GET /static/journal-catalog/en-US.js returned {en_code}, expected 200"
                    )
                if withheld_code != 404:
                    errors.append(
                        f"live GET /static/journal-catalog/{withheld_probe_tag}.js returned {withheld_code}, expected 404"
                    )
        finally:
            try:
                if extract is not None and sys.platform == "linux":
                    seen = _extract_processes(extract)
                    if proc.poll() is None and not any(p.startswith(f"{proc.pid} ") for p in seen):
                        errors.append("process scan missed the live extracted supervisor")
            except OSError as exc:
                errors.append(f"cannot check supervisor process: {exc}")
            finally:
                _kill_process_group(proc)
            # The parent-loss coordinator has its own process group and may
            # still be writing to the journal after the supervisor is gone.
            if extract is not None and sys.platform == "linux":
                start = time.monotonic()
                try:
                    while live := _extract_processes(extract):
                        if time.monotonic() - start >= 30:
                            errors.append("still running after 30s: " + ", ".join(live))
                            print(errors[-1], file=sys.stderr, flush=True)
                            break
                        time.sleep(0.05)
                    details["post_kill_exit"] = {
                        "waited_s": round(time.monotonic() - start, 3),
                        "still_running": live,
                    }
                except OSError as exc:
                    errors.append(f"cannot check extracted processes: {exc}")
    if errors and stderr_log.is_file():
        tail_text = stderr_log.read_text(encoding="utf-8", errors="replace")[-1000:]
        if tail_text.strip():
            details["stderr_tail"] = tail_text
    return errors, details


def check_daemon_health(
    *,
    extract: Optional[pathlib.Path] = None,
    repo_root: pathlib.Path,
    bin_dir: Optional[pathlib.Path],
    port: Optional[int],
    direct_port: Optional[int],
    require_live: bool,
) -> tuple[str, dict[str, Any]]:
    if bin_dir is None:
        if require_live:
            return "FAIL", {
                "errors": ["--require-live set but no host binary dir available"]
            }
        return "SKIP", {"reason": "no host-runnable binary dir supplied"}
    core = bin_dir / "solstone-core"
    if not core.is_file():
        return "FAIL", {"errors": [f"solstone-core missing in {bin_dir}"]}

    p1 = port if port is not None else _alloc_ephemeral_port(set())
    p2 = direct_port if direct_port is not None else _alloc_ephemeral_port({p1})
    withheld_tag = _pick_withheld_probe_tag(repo_root)
    with tempfile.TemporaryDirectory(prefix="solstone-e2e-daemon-") as td:
        root = pathlib.Path(td)
        home_dir = root / "home"
        journal_dir = root / "journal"
        home_dir.mkdir()
        setup_errors, setup_details = _bind_isolated_installation(
            bin_dir=bin_dir,
            home_dir=home_dir,
            journal_dir=journal_dir,
            port=p1,
            accept_existing=False,
        )
        if setup_errors:
            return "FAIL", {"setup": setup_details, "errors": setup_errors}
        errors, details = _run_supervisor_cycle(
            core_bin=core,
            extract=extract,
            home_dir=home_dir,
            journal_dir=journal_dir,
            port=p1,
            direct_port=p2,
            probe_catalog=True,
            withheld_probe_tag=withheld_tag,
        )
        details["setup"] = setup_details
    if errors:
        details["errors"] = errors
        return "FAIL", details
    return "PASS", details


def check_upgrade_safety(
    *,
    extract: Optional[pathlib.Path] = None,
    platform: str,
    manifest: dict[str, Any],
    served_dist_dir: Optional[pathlib.Path],
    bin_dir: Optional[pathlib.Path],
    port: Optional[int],
    direct_port: Optional[int],
    require_live: bool,
) -> tuple[str, dict[str, Any]]:
    errors: list[str] = []
    details: dict[str, Any] = {}
    cand_ver = parse_semver(manifest["version"])
    checked_anything = False

    if served_dist_dir is not None:
        checked_anything = True
        try:
            _, served_manifest = select_manifest(
                served_dist_dir, platform=platform, target=manifest["target"]
            )
            served_ver = parse_semver(served_manifest["version"])
            details["served_version"] = served_manifest["version"]
            if cand_ver < served_ver:
                errors.append(
                    f"candidate version {manifest['version']} < served predecessor {served_manifest['version']}"
                )
        except (PreconditionError, ValueError) as exc:
            errors.append(f"invalid --served-dist-dir: {exc}")

    if bin_dir is not None:
        core = bin_dir / "solstone-core"
        if not core.is_file():
            errors.append(f"solstone-core missing in {bin_dir}")
        else:
            checked_anything = True
            p1 = port if port is not None else _alloc_ephemeral_port(set())
            p2 = direct_port if direct_port is not None else _alloc_ephemeral_port({p1})
            with tempfile.TemporaryDirectory(prefix="solstone-e2e-upgrade-") as td:
                root = pathlib.Path(td)
                home_dir = root / "home"
                journal_dir = root / "journal"
                home_dir.mkdir()
                setup1_errs, setup1_det = _bind_isolated_installation(
                    bin_dir=bin_dir,
                    home_dir=home_dir,
                    journal_dir=journal_dir,
                    port=p1,
                    accept_existing=False,
                )
                details["setup_1"] = setup1_det
                if setup1_errs:
                    errors.extend(setup1_errs)
                    d1, d2 = {}, {}
                else:
                    errs1, d1 = _run_supervisor_cycle(
                        core_bin=core,
                        extract=extract,
                        home_dir=home_dir,
                        journal_dir=journal_dir,
                        port=p1,
                        direct_port=p2,
                        probe_catalog=False,
                    )
                    errors.extend(errs1)
                    d2 = {}
                    if not errs1:
                        setup2_errs, setup2_det = _bind_isolated_installation(
                            bin_dir=bin_dir,
                            home_dir=home_dir,
                            journal_dir=journal_dir,
                            port=p1,
                            accept_existing=True,
                        )
                        details["setup_2"] = setup2_det
                        if setup2_errs:
                            errors.extend(setup2_errs)
                        else:
                            errs2, d2 = _run_supervisor_cycle(
                                core_bin=core,
                                extract=extract,
                                home_dir=home_dir,
                                journal_dir=journal_dir,
                                port=p1,
                                direct_port=p2,
                                probe_catalog=False,
                            )
                            errors.extend(errs2)
                details["cycle_1"] = d1
                details["cycle_2"] = d2
    elif require_live:
        errors.append("--require-live set but no host binary dir available for restart cycle")

    if not checked_anything and not errors:
        return "SKIP", {
            "reason": "neither --served-dist-dir nor host binary dir supplied"
        }

    if errors:
        details["errors"] = errors
        return "FAIL", details
    return "PASS", details


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="run_installed_e2e.py",
        description="Standing installed-candidate end-to-end suite for solstone-journal.",
    )
    parser.add_argument("--platform", choices=("linux", "windows"), required=True)
    parser.add_argument(
        "--target",
        help="Optional target triple disambiguator (e.g. linux-x86_64, windows-aarch64)",
    )
    parser.add_argument(
        "--suite", choices=("smoke", "full", "diff"), default="smoke"
    )
    parser.add_argument("--dist-dir", type=pathlib.Path)
    parser.add_argument("--out", type=pathlib.Path)
    parser.add_argument(
        "--repo-root",
        type=pathlib.Path,
        default=pathlib.Path(__file__).resolve().parents[2],
    )
    parser.add_argument(
        "--changed-since",
        help="Git ref for --suite diff (e.g. origin/main or predecessor commit)",
    )
    parser.add_argument("--installed-bin-dir", type=pathlib.Path)
    parser.add_argument(
        "--extract-live",
        action="store_true",
        help="Extract Linux .tar.gz into a temporary directory to run live CLI/daemon checks",
    )
    parser.add_argument(
        "--require-live",
        action="store_true",
        help="Fail closed instead of SKIP when host-runnable binaries are unavailable",
    )
    parser.add_argument("--served-dist-dir", type=pathlib.Path)
    parser.add_argument("--expect-version")
    parser.add_argument("--expect-commit")
    parser.add_argument("--port", type=int)
    parser.add_argument("--direct-port", type=int)
    parser.add_argument("--plan", action="store_true")
    return parser


def main(argv: Optional[list[str]] = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    try:
        return _run(args)
    except PreconditionError as exc:
        print(f"installed-e2e: {exc}", file=sys.stderr)
        return 2


def _write_summary(out_dir: pathlib.Path, summary: dict[str, Any]) -> None:
    (out_dir / "summary.json").write_text(
        json.dumps(summary, indent=2) + "\n", encoding="utf-8"
    )
    print(json.dumps(summary, indent=2))


def _run(args: argparse.Namespace) -> int:
    if args.target is not None:
        try:
            _validate_target(args.target, platform=args.platform, label="--target")
        except ValueError as exc:
            raise PreconditionError(str(exc)) from None
    if args.port is not None and (
        args.port in FORBIDDEN_PORTS or not (1024 <= args.port <= 65535)
    ):
        raise PreconditionError(
            f"--port {args.port} refused (forbidden ports: {sorted(FORBIDDEN_PORTS)}, valid range 1024..65535)"
        )
    if args.direct_port is not None and (
        args.direct_port in FORBIDDEN_PORTS or not (1024 <= args.direct_port <= 65535)
    ):
        raise PreconditionError(
            f"--direct-port {args.direct_port} refused (forbidden ports: {sorted(FORBIDDEN_PORTS)}, valid range 1024..65535)"
        )
    if (
        args.port is not None
        and args.direct_port is not None
        and args.port == args.direct_port
    ):
        raise PreconditionError("--port and --direct-port must be distinct")

    if args.expect_version is not None and not SEMVER_RE.fullmatch(args.expect_version):
        raise PreconditionError(f"invalid --expect-version: {args.expect_version!r}")
    if args.expect_commit is not None and not HEX40_RE.fullmatch(args.expect_commit):
        raise PreconditionError(f"invalid --expect-commit: {args.expect_commit!r}")
    if args.extract_live and args.platform != "linux":
        raise PreconditionError("--extract-live is supported only on --platform linux")

    repo_root = args.repo_root.resolve()
    include_live_baseline = bool(args.installed_bin_dir or args.extract_live)

    changed_files: list[str] = []
    triggered_reasons: dict[str, list[str]] = {}
    if args.suite == "full":
        selected_checks = list(ALL_CHECKS)
    elif args.suite == "smoke":
        selected_checks = ["package-integrity", "update-boundary"]
        if include_live_baseline:
            selected_checks.extend(["cli-surface", "daemon-health"])
    else:
        if not args.changed_since:
            raise PreconditionError("--suite diff requires --changed-since <git-ref>")
        changed_files = git_changed_files(repo_root, args.changed_since)
        selected_checks, triggered_reasons = classify_changed_files(
            changed_files, include_live_baseline=include_live_baseline
        )

    if args.plan:
        print(
            json.dumps(
                {
                    "schema": PLAN_SCHEMA,
                    "platform": args.platform,
                    "target": args.target,
                    "suite": args.suite,
                    "selected_checks": selected_checks,
                    "changed_files": changed_files,
                    "triggered_reasons": triggered_reasons,
                },
                indent=2,
            )
        )
        return 0

    if args.dist_dir is None or args.out is None:
        raise PreconditionError("--dist-dir and --out are required unless --plan is set")
    if args.out.exists() or args.out.is_symlink():
        raise PreconditionError(
            f"--out already exists or is a symlink (refusing overwrite): {args.out}"
        )
    dist_dir = args.dist_dir.resolve()
    if not dist_dir.is_dir():
        raise PreconditionError(f"--dist-dir is not a directory: {dist_dir}")

    started_at = utc_now_iso()
    try:
        args.out.mkdir(parents=True, exist_ok=False)
    except FileExistsError:
        raise PreconditionError(f"--out already exists: {args.out}") from None

    try:
        manifest_path, manifest = select_manifest(
            dist_dir, platform=args.platform, target=args.target
        )
    except ValueError as exc:
        summary = {
            "schema": SCHEMA,
            "verdict": "FAIL",
            "platform": args.platform,
            "target": args.target,
            "suite": args.suite,
            "version": None,
            "commit": None,
            "started_at": started_at,
            "ended_at": utc_now_iso(),
            "checks": [
                {
                    "name": "manifest-discovery",
                    "verdict": "FAIL",
                    "details": {"errors": [str(exc)]},
                    "duration_s": 0.0,
                }
            ],
        }
        _write_summary(args.out, summary)
        return 1

    extracted_tmp: Optional[tempfile.TemporaryDirectory[str]] = None
    live_bin_dir: Optional[pathlib.Path] = (
        args.installed_bin_dir.resolve() if args.installed_bin_dir else None
    )
    check_rows: list[dict[str, Any]] = []
    commit_seen: Optional[str] = None
    try:
        if live_bin_dir is None and args.extract_live:
            tar_name = (
                f"solstone-journal-{manifest['version']}-{manifest['target']}.tar.gz"
            )
            tar_path = dist_dir / tar_name
            t0 = time.monotonic()
            try:
                if tar_name not in manifest["files"]:
                    raise ValueError(f"tarball {tar_name!r} absent from manifest files")
                extracted_tmp = tempfile.TemporaryDirectory(
                    prefix="solstone-e2e-extract-"
                )
                live_bin_dir = _safe_extract_linux_tar(
                    tar_path, pathlib.Path(extracted_tmp.name)
                )
            except (ValueError, OSError, tarfile.TarError) as exc:
                check_rows.append(
                    {
                        "name": "extract-live",
                        "verdict": "FAIL",
                        "details": {"errors": [str(exc)]},
                        "duration_s": round(time.monotonic() - t0, 3),
                    }
                )
                summary = {
                    "schema": SCHEMA,
                    "verdict": "FAIL",
                    "platform": args.platform,
                    "target": manifest["target"],
                    "suite": args.suite,
                    "version": manifest["version"],
                    "commit": None,
                    "started_at": started_at,
                    "ended_at": utc_now_iso(),
                    "checks": check_rows,
                }
                _write_summary(args.out, summary)
                return 1

        runners: dict[str, Callable[[], tuple[str, dict[str, Any]]]] = {
            "package-integrity": lambda: check_package_integrity(
                dist_dir=dist_dir,
                platform=args.platform,
                manifest_path=manifest_path,
                manifest=manifest,
                expect_version=args.expect_version,
                expect_commit=args.expect_commit,
            ),
            "update-boundary": lambda: check_update_boundary(
                repo_root=repo_root,
                dist_dir=dist_dir,
                platform=args.platform,
                manifest=manifest,
                expect_commit=args.expect_commit,
            ),
            "locale-withholding": lambda: check_locale_withholding(
                repo_root=repo_root,
                dist_dir=dist_dir,
                platform=args.platform,
                manifest=manifest,
            ),
            "cli-surface": lambda: check_cli_surface(
                bin_dir=live_bin_dir,
                expected_version=manifest["version"],
                require_live=args.require_live,
            ),
            "daemon-health": lambda: check_daemon_health(
                repo_root=repo_root,
                bin_dir=live_bin_dir,
                extract=pathlib.Path(extracted_tmp.name).resolve() if extracted_tmp else None,
                port=args.port,
                direct_port=args.direct_port,
                require_live=args.require_live,
            ),
            "upgrade-safety": lambda: check_upgrade_safety(
                platform=args.platform,
                manifest=manifest,
                served_dist_dir=(
                    args.served_dist_dir.resolve() if args.served_dist_dir else None
                ),
                bin_dir=live_bin_dir,
                extract=pathlib.Path(extracted_tmp.name).resolve() if extracted_tmp else None,
                port=args.port,
                direct_port=args.direct_port,
                require_live=args.require_live,
            ),
        }

        for name in selected_checks:
            t0 = time.monotonic()
            try:
                verdict, details = runners[name]()
            except OSError as exc:
                verdict, details = "FAIL", {"errors": [str(exc)]}
            dur = round(time.monotonic() - t0, 3)
            if commit_seen is None and isinstance(details.get("commit"), str):
                commit_seen = details["commit"]
            check_rows.append(
                {
                    "name": name,
                    "verdict": verdict,
                    "details": details,
                    "duration_s": dur,
                }
            )
    finally:
        if extracted_tmp is not None:
            extracted_tmp.cleanup()

    overall = (
        "PASS"
        if all(row["verdict"] in ("PASS", "SKIP") for row in check_rows)
        else "FAIL"
    )
    summary = {
        "schema": SCHEMA,
        "verdict": overall,
        "platform": args.platform,
        "target": manifest["target"],
        "suite": args.suite,
        "version": manifest["version"],
        "commit": commit_seen,
        "started_at": started_at,
        "ended_at": utc_now_iso(),
        "checks": check_rows,
    }
    _write_summary(args.out, summary)
    return 0 if overall == "PASS" else 1


if __name__ == "__main__":
    raise SystemExit(main())

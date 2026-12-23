#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Dev/test-only en-XA pseudo-locale sweep for Journal for Mac.

Transforms SolstoneJournalMac_JournalRuntime (en-US.lproj/Journal.strings and
Journal.stringsdict) and the four pinned dependency bundles (JournalMarkKit,
SetupChrome, SolstoneCore, UpdateKit en-US.lproj/Mac.strings) into bracketed,
vowel-expanded `⟦...⟧` BEFORE placeholder interpolation inside a throwaway APFS
clone of the built .xctest bundle. Also transforms a staged copy of the
synthetic setup-copy.json fixture (preserving `{name}` tokens). Leaves all
committed Localization/ files, Fixtures/setup-copy.json, and
i18n/generated-lock.json byte-unchanged.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parent.parent

RUNTIME_BUNDLE = "SolstoneJournalMac_JournalRuntime"
DEP_BUNDLES = (
    "solstone_JournalMarkKit",
    "solstone_SetupChrome",
    "solstone_SolstoneCore",
    "solstone_UpdateKit",
)
ALL_BUNDLES = (RUNTIME_BUNDLE,) + DEP_BUNDLES

CANARY_KEYS = (
    "JournalRuntime",
    "JournalMarkKit",
    "SetupChrome",
    "SolstoneCore",
    "UpdateKit",
)

PLURAL_KEYS = frozenset({"zero", "one", "two", "few", "many", "other"})

VOWEL_MAP = str.maketrans({
    "a": "áá",
    "e": "éé",
    "i": "íí",
    "o": "óó",
    "u": "úú",
    "A": "ÁÁ",
    "E": "ÉÉ",
    "I": "ÍÍ",
    "O": "ÓÓ",
    "U": "ÚÚ",
})

# Matches printf placeholders including nested .stringsdict references (%1$#@total@).
PRINTF_RE = re.compile(
    r"%%|%(?:\d+\$)?#@[^@]+@|%(?:\d+\$)?[-+ #0]*(?:\d+|\*)?(?:\.(?:\d+|\*))?(?:hh|h|ll|l|q|z|t|j)?[@dDiIuUxXoOeEfFgGcCsSp]"
)
SETUP_PLACEHOLDER_RE = re.compile(r"\{[A-Za-z_][A-Za-z0-9_]*\}")

# Keep fixed product marks and inline technical tokens intact inside brackets.
PROTECTED_INLINE_RE = re.compile(
    r"https?://[^\s,);]+"
    r"|[^\s@]+@solstone\.app"
    r"|~/Library/Application Support/[^\n)]+"
    r"|~/[^\s,)]+"
    r"|/usr/bin/[A-Za-z0-9._-]+"
    r"|--[A-Za-z0-9-]+"
    r"|\bsolstone journal install-models --required-only\b"
    r"|\bsolstone journal setup\b"
    r"|\bsolstone\.me\b"
    r"|\bsolstone\.app\b"
    r"|\bsol pbc\b"
    r"|\bsolstone\b"
    r"|\bvit\b",
    re.IGNORECASE,
)

# Whole-phrase marks and proper/OS names allowed outside ⟦...⟧ when passed
# dynamically or emitted by system chrome. Never add common English UI words here.
ALLOWED_PHRASES = (
    "solstone.me",
    "solstone.app",
    "sol pbc",
)

# Distinctive synthetic fixture tokens and exact single-token proper/OS/unit
# values used in PseudoLocaleTests. Common UI words are intentionally absent.
ALLOWED_TOKENS = frozenset({
    "solstone",
    "vit",
    "macOS",
    "URL",
    "PDF",
    "HTTP",
    "HTTPS",
    "JSON",
    "IP",
    "QR",
    "API",
    "BYO",
    "GPU",
    "GPUs",
    "arm64",
    "x86_64",
    "KB",
    "MB",
    "GB",
    "KiB",
    "MiB",
    "GiB",
    "ms",
    "go.solstone.app",
    "support@solstone.app",
    "link.solstone.app",
    "updates.solstone.app",
    # Synthetic fixtures owned by PseudoLocaleTests.swift
    "FxHost",
    "FxJournal",
    "FxPhone",
    "FxLaptop",
    "FxPeer",
    "FxOwner",
    "FxDevice",
    "FxFolder",
    "FxAltFolder",
    "FxLib",
    "fx-journal.example",
    "fx-path",
    "FxMarkWordAlpha",
    "FxMarkWordBeta",
    "FxIconAlpha",
    "FxIconBeta",
    "FxColorAlpha",
    "FxColorBeta",
    "fx-prop-1",
    "fx-att-1",
    "fx-sp-1",
    "fx-nonce-1",
    "fx-cid-1",
    "fx-peer-1",
    "fx-phone-1",
    "fx-phone-2",
    "fx-lib",
})

SCOPED_ALLOWED_TOKENS = {
    # This app's own name, which its update lines show untranslated.
    "app_name": frozenset({
        "journal",
    }),
    "about_tech": frozenset({
        "macos",
        "linux",
        "windows",
        "arm64",
        "x86_64",
    }),
    "device_detail": frozenset({
        "Jan",
        "Feb",
        "Mar",
        "Apr",
        "May",
        "Jun",
        "Jul",
        "Aug",
        "Sep",
        "Oct",
        "Nov",
        "Dec",
        "ago",
        "second",
        "seconds",
        "minute",
        "minutes",
        "hour",
        "hours",
        "day",
        "days",
        "week",
        "weeks",
        "month",
        "months",
        "year",
        "years",
        "yesterday",
    }),
    "pairing_error": frozenset({
        "fx-reason-alpha",
    }),
    "setup_error": frozenset({
        "fx-err-01",
        "fx-step-alpha",
        "fx-log-alpha",
    }),
    "ax_view": frozenset({
        # JournalMark.uiTestSample identity vocabulary (intentional untranslated mark words)
        "amber",
        "bug",
        "lime",
        "gem",
        "afoot",
        "unfixed",
        # NSByteCountFormatter zero output and system date/relative formatters
        "Zero",
        "Jan",
        "Feb",
        "Mar",
        "Apr",
        "May",
        "Jun",
        "Jul",
        "Aug",
        "Sep",
        "Oct",
        "Nov",
        "Dec",
        "ago",
        "second",
        "seconds",
        "minute",
        "minutes",
        "hour",
        "hours",
        "day",
        "days",
        "week",
        "weeks",
        "month",
        "months",
        "year",
        "years",
        "yesterday",
        "tmp",
        # Synthetic error/step fixtures rendered in views
        "fx-err-01",
        "fx-reason-alpha",
        "fx-step-alpha",
        "fx-log-alpha",
        "fx-health",
        "fx-gate",
    }),
}
SCOPED_ALLOWED_TOKENS["ax_run_state"] = (
    SCOPED_ALLOWED_TOKENS["ax_view"] | SCOPED_ALLOWED_TOKENS["about_tech"]
)

REQUIRED_SCENARIOS = frozenset({
    "canary.JournalRuntime",
    "canary.JournalMarkKit",
    "canary.SetupChrome",
    "canary.SolstoneCore",
    "canary.UpdateKit",
    "plural.doctorSummary.one",
    "plural.doctorSummary.other",
    "window.title.setup",
    "window.title.home",
    "setup.copy.name_nil",
    "setup.copy.downloads",
    "devices.network.home",
    "devices.network.local",
    "devices.network.unknown",
    "devices.lastSeen.relative",
    "devices.notReady",
    "pairing.openFailed.duplicate",
    "pairing.openFailed.reason",
    "admin.terminal.menu",
    "admin.terminal.failure",
    "updates.journal",
    "about.block",
    "lock.copy",
    "ax.walk.nonempty",
})

BRACKET_RE = re.compile(r"⟦[^⟦⟧]*⟧")
ASCII_WORD_RE = re.compile(r"[A-Za-z][A-Za-z0-9._:/-]*")
PHRASE_RES = tuple(
    re.compile(r"(?<![A-Za-z])" + re.escape(p) + r"(?![A-Za-z])")
    for p in ALLOWED_PHRASES
)

MIN_RENDER_COUNT = 40
MIN_TOTAL_ENTRIES = 240


def transform_text_segment(segment: str) -> str:
    if not re.search(r"[A-Za-z]", segment):
        return segment
    leading_len = len(segment) - len(segment.lstrip())
    trailing_len = len(segment) - len(segment.rstrip())
    leading = segment[:leading_len]
    trailing = segment[len(segment) - trailing_len :] if trailing_len else ""
    core = segment[leading_len : len(segment) - trailing_len if trailing_len else len(segment)]

    parts: list[str] = []
    pos = 0
    for match in PROTECTED_INLINE_RE.finditer(core):
        if match.start() > pos:
            parts.append(core[pos : match.start()].translate(VOWEL_MAP))
        parts.append(match.group(0))
        pos = match.end()
    if pos < len(core):
        parts.append(core[pos:].translate(VOWEL_MAP))
    return f"{leading}⟦{''.join(parts)}⟧{trailing}"


def _pseudo_with_pattern(template: str, pattern: re.Pattern[str], label: str) -> str:
    out: list[str] = []
    pos = 0
    for match in pattern.finditer(template):
        if match.start() > pos:
            out.append(transform_text_segment(template[pos : match.start()]))
        out.append(match.group(0))
        pos = match.end()
    if pos < len(template):
        out.append(transform_text_segment(template[pos:]))
    result = "".join(out)
    before = pattern.findall(template)
    after = pattern.findall(result)
    if before != after:
        raise ValueError(f"{label} placeholder mismatch: {template!r} -> {result!r}")
    # Ensure brackets are balanced.
    if result.count("⟦") != result.count("⟧"):
        raise ValueError(f"unbalanced brackets: {template!r} -> {result!r}")
    return result


def pseudo_localize_template(template: str) -> str:
    """Wrap each literal text segment between printf specifiers in ⟦...⟧."""
    return _pseudo_with_pattern(template, PRINTF_RE, "printf")


def pseudo_localize_setup_value(value: str) -> str:
    """Wrap literal text in setup-copy.json preserving {placeholder} tokens."""
    return _pseudo_with_pattern(value, SETUP_PLACEHOLDER_RE, "setup")


def transform_setup_copy_obj(obj, parent_key: str | None = None):
    if isinstance(obj, dict):
        return {
            k: v if k in {"schema", "id"} else transform_setup_copy_obj(v, parent_key=k)
            for k, v in obj.items()
        }
    if isinstance(obj, list):
        return [transform_setup_copy_obj(item, parent_key=parent_key) for item in obj]
    if isinstance(obj, str):
        return pseudo_localize_setup_value(obj)
    return obj


def transform_strings_plist(data: bytes) -> tuple[bytes, int]:
    obj = plistlib.loads(data)
    if not isinstance(obj, dict):
        raise ValueError(".strings root must be a dict")
    transformed = {}
    for key, value in obj.items():
        if not isinstance(value, str):
            raise ValueError(f".strings value for {key} is not a string")
        transformed[key] = pseudo_localize_template(value)
    return plistlib.dumps(transformed, fmt=plistlib.FMT_XML), len(transformed)


def transform_stringsdict_node(node):
    if not isinstance(node, dict):
        raise ValueError(".stringsdict entry must be a dict")
    out = {}
    for key, value in node.items():
        if isinstance(value, dict):
            out[key] = transform_stringsdict_node(value)
        elif (key in PLURAL_KEYS or key == "NSStringLocalizedFormatKey") and isinstance(value, str):
            out[key] = pseudo_localize_template(value)
        else:
            out[key] = value
    return out


def _collect_stringsdict_leaves(node) -> list[str]:
    leaves: list[str] = []
    if not isinstance(node, dict):
        return leaves
    for key, value in node.items():
        if isinstance(value, dict):
            leaves.extend(_collect_stringsdict_leaves(value))
        elif (key in PLURAL_KEYS or key == "NSStringLocalizedFormatKey") and isinstance(value, str):
            leaves.append(value)
    return leaves


def transform_stringsdict_plist(data: bytes) -> tuple[bytes, int]:
    obj = plistlib.loads(data)
    if not isinstance(obj, dict):
        raise ValueError(".stringsdict root must be a dict")
    transformed = {k: transform_stringsdict_node(v) for k, v in obj.items()}
    return plistlib.dumps(transformed, fmt=plistlib.FMT_XML), len(transformed)


def check_protected_slots(root: Path) -> list[str]:
    """Verify every non-whitespace protected_slots literal survives unmutated in en-XA."""
    meta_dir = root / "i18n/catalog/meta"
    catalog_templates: dict[str, list[str]] = {}
    en_dir = root / "Sources/JournalRuntime/Localization/en-US.lproj"
    sp = en_dir / "Journal.strings"
    if sp.is_file():
        for k, v in plistlib.loads(sp.read_bytes()).items():
            catalog_templates[k] = [v]
    sdp = en_dir / "Journal.stringsdict"
    if sdp.is_file():
        for k, v in plistlib.loads(sdp.read_bytes()).items():
            catalog_templates[k] = _collect_stringsdict_leaves(v)

    failures: list[str] = []
    for meta_path in sorted(meta_dir.glob("*.json")):
        meta = json.loads(meta_path.read_text())
        slots = [s for s in meta.get("protected_slots", []) if s.get("kind") != "whitespace"]
        if not slots:
            continue
        msg_id = meta_path.stem
        res_key = "m" + msg_id.encode("utf-8").hex()
        sources = catalog_templates.get(res_key)
        if not sources:
            continue
        for source in sources:
            xa = pseudo_localize_template(source)
            for slot in slots:
                val = slot.get("value", "")
                if val and val in source and val not in xa:
                    failures.append(f"{msg_id}: protected slot {slot.get('name')}={val!r} mutated in {xa!r}")
    return failures


def snapshot_committed_hashes(root: Path) -> dict[str, str]:
    targets = [
        root / "i18n/generated-lock.json",
        root / "Tests/JournalRuntimeTests/Fixtures/setup-copy.json",
    ]
    loc_dir = root / "Sources/JournalRuntime/Localization"
    if loc_dir.is_dir():
        targets.extend(sorted(p for p in loc_dir.rglob("*") if p.is_file()))
    return {
        str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in sorted(targets)
        if p.is_file()
    }


def find_unbracketed_hits(text: str, scope: str = "ui") -> list[str]:
    stripped = text
    while BRACKET_RE.search(stripped):
        stripped = BRACKET_RE.sub(" ", stripped)
    for rx in PHRASE_RES:
        stripped = rx.sub(" ", stripped)
    # Remove URLs, emails, and synthetic filesystem paths.
    stripped = re.sub(r"https?://[^\s,);]+", " ", stripped)
    stripped = re.sub(r"[^\s@]+@solstone\.app", " ", stripped)
    stripped = re.sub(r"/Users/FxOwner/[^\s,;)]*", " ", stripped)
    stripped = re.sub(r"/tmp/[^\s,;)]*", " ", stripped)
    stripped = re.sub(r"~/[^\s,;)]*", " ", stripped)
    scoped = SCOPED_ALLOWED_TOKENS.get(scope, frozenset())

    hits: list[str] = []
    for match in ASCII_WORD_RE.finditer(stripped):
        token = match.group(0).strip(".,:;!?()[]{}\"'`<>")
        if not token:
            continue
        if token in ALLOWED_TOKENS or token in scoped:
            continue
        if re.fullmatch(r"v?\d+(?:\.\d+)+(?:-[A-Za-z0-9]+)?", token):
            continue
        hits.append(token)
    return hits


def check_unbalanced_brackets(text: str) -> bool:
    depth = 0
    for ch in text:
        if ch == "⟦":
            depth += 1
        elif ch == "⟧":
            depth -= 1
            if depth < 0:
                return True
    return depth != 0


def clone_bundle(src: Path, dst: Path) -> None:
    if sys.platform == "darwin":
        res = subprocess.run(["cp", "-cR", str(src), str(dst)], check=False)
        if res.returncode == 0:
            return
    shutil.copytree(src, dst, symlinks=True)


def locate_xctest(bin_path: Path) -> Path:
    preferred = bin_path / "journalTests.xctest"
    if preferred.is_dir():
        return preferred
    candidates = sorted(p for p in bin_path.glob("*.xctest") if p.is_dir())
    if len(candidates) == 1:
        return candidates[0]
    raise SystemExit(f"could not uniquely locate .xctest bundle under {bin_path}: {candidates}")


def stage_pseudo_xctest(bin_path: Path, stage_dir: Path) -> tuple[Path, dict[str, dict[str, int]]]:
    src_xctest = locate_xctest(bin_path)
    dst_xctest = stage_dir / src_xctest.name
    clone_bundle(src_xctest, dst_xctest)

    counts: dict[str, dict[str, int]] = {}
    for bundle_name in ALL_BUNDLES:
        bundle_res = dst_xctest / "Contents/Resources" / f"{bundle_name}.bundle/Contents/Resources"
        en_dir = bundle_res / "en-US.lproj"
        if not en_dir.is_dir():
            raise SystemExit(f"missing en-US.lproj in staged bundle: {en_dir}")
        for child in list(bundle_res.iterdir()):
            if child.name.endswith(".lproj") and child.name != "en-US.lproj":
                shutil.rmtree(child)
        target_counts: dict[str, int] = {}
        for strings_path in sorted(en_dir.glob("*.strings")):
            raw = strings_path.read_bytes()
            orig_keys = set(plistlib.loads(raw).keys())
            out, n = transform_strings_plist(raw)
            new_keys = set(plistlib.loads(out).keys())
            if orig_keys != new_keys:
                raise SystemExit(f"key parity mismatch in {strings_path}")
            strings_path.write_bytes(out)
            target_counts[strings_path.name] = n
        for sd_path in sorted(en_dir.glob("*.stringsdict")):
            raw = sd_path.read_bytes()
            orig_keys = set(plistlib.loads(raw).keys())
            out, n = transform_stringsdict_plist(raw)
            new_keys = set(plistlib.loads(out).keys())
            if orig_keys != new_keys:
                raise SystemExit(f"key parity mismatch in {sd_path}")
            sd_path.write_bytes(out)
            target_counts[sd_path.name] = n
        if not target_counts:
            raise SystemExit(f"no .strings or .stringsdict found in {en_dir}")
        counts[bundle_name] = target_counts

    if shutil.which("codesign"):
        subprocess.run(["codesign", "--force", "--sign", "-", str(dst_xctest)], check=True)
    return dst_xctest, counts


def stage_pseudo_setup_copy(root: Path, stage_dir: Path) -> Path:
    src = root / "Tests/JournalRuntimeTests/Fixtures/setup-copy.json"
    obj = json.loads(src.read_text(encoding="utf-8"))
    transformed = transform_setup_copy_obj(obj)
    default_line = transformed["thinking"]["default_line"]
    if "{size}" not in default_line:
        raise SystemExit(f"setup-copy.json default_line lost {{size}}: {default_line!r}")
    out_path = stage_dir / "setup-copy-en-XA.json"
    out_path.write_text(json.dumps(transformed, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return out_path


def resolve_testing_helper() -> Path:
    swift_bin = Path(subprocess.check_output(["xcrun", "--find", "swift"], text=True).strip())
    helper = swift_bin.parent.parent / "libexec/swift/pm/swiftpm-testing-helper"
    if not helper.is_file():
        raise SystemExit(f"swiftpm-testing-helper not found at {helper}")
    return helper


def self_test() -> int:
    # Template wrapping happens BEFORE placeholder interpolation (trailing, mid-string, multi-arg).
    sample = pseudo_localize_template("no answer: %1$@")
    assert sample == "⟦nóó áánswéér:⟧ %1$@", f"unexpected: {sample!r}"
    assert find_unbracketed_hits(sample.replace("%1$@", "execution")) == ["execution"]
    assert find_unbracketed_hits(sample.replace("%1$@", "⟦rééáásóón⟧")) == []

    multi = pseudo_localize_template("before %1$@ middle %2$lld after")
    assert multi == "⟦bééfóóréé⟧ %1$@ ⟦mííddléé⟧ %2$lld ⟦ááftéér⟧", f"unexpected multi: {multi!r}"
    rendered_multi = multi.replace("%1$@", "SYNTH_ARG").replace("%2$lld", "42")
    stripped_multi = BRACKET_RE.sub(" ", rendered_multi)
    assert "SYNTH_ARG" in stripped_multi and "42" in stripped_multi, f"arg lost after strip: {stripped_multi!r}"
    assert find_unbracketed_hits(rendered_multi) == ["SYNTH_ARG"]

    # Nested .stringsdict refs and NSStringLocalizedFormatKey stay intact while wrapping static text.
    nested = pseudo_localize_template("doctor: %1$#@total@")
    assert nested == "⟦dóóctóór:⟧ %1$#@total@", f"unexpected nested: {nested!r}"
    sd_node = transform_stringsdict_node({
        "NSStringLocalizedFormatKey": "prefix %1$#@q@ suffix",
        "q": {"NSStringFormatSpecTypeKey": "NSStringPluralRuleType", "one": "%1$lld item", "other": "%1$lld items"},
    })
    assert sd_node["NSStringLocalizedFormatKey"] == "⟦prééfííx⟧ %1$#@q@ ⟦súúffííx⟧", sd_node

    # Setup copy preserves {size} and schema/id keys.
    setup_src = json.loads((ROOT / "Tests/JournalRuntimeTests/Fixtures/setup-copy.json").read_text(encoding="utf-8"))
    setup_xa = transform_setup_copy_obj(setup_src)
    assert setup_xa["schema"] == "solstone.setup-copy.v1"
    assert "{size}" in setup_xa["thinking"]["default_line"]
    assert "⟦" in setup_xa["welcome"]["title"] and "⟧" in setup_xa["welcome"]["title"]
    assert setup_xa["thinking"]["choices"][0]["id"] == "local"

    # Fixed marks stay verbatim inside brackets; common UI/app words & unknown wire tokens are NEVER allowlisted.
    brand = pseudo_localize_template("the solstone app by sol pbc")
    assert "solstone" in brand and "sol pbc" in brand and brand.startswith("⟦") and brand.endswith("⟧"), brand
    for word in (
        "status", "unavailable", "running", "journal", "home", "local", "enter", "name",
        "devices", "loading", "bytes", "macos", "Terminal", "Finder", "Sparkle", "wire_unknown_net",
    ):
        assert find_unbracketed_hits(word) == [word], f"common word leaked into allowlist: {word}"

    # Transform every committed JournalRuntime en-US .strings & .stringsdict without mutating disk.
    en_dir = ROOT / "Sources/JournalRuntime/Localization/en-US.lproj"
    sp = en_dir / "Journal.strings"
    assert sp.is_file(), f"missing {sp}"
    strings_out, n_strings = transform_strings_plist(sp.read_bytes())
    strings_parsed = plistlib.loads(strings_out)
    for k, v in strings_parsed.items():
        assert not check_unbalanced_brackets(v), f"unbalanced brackets in {k}: {v!r}"
    sdp = en_dir / "Journal.stringsdict"
    n_sd = 0
    if sdp.is_file():
        _, n_sd = transform_stringsdict_plist(sdp.read_bytes())
    ps_failures = check_protected_slots(ROOT)
    assert not ps_failures, "protected slot failures:\n" + "\n".join(ps_failures)
    print(f"pseudo-locale self-test ok: strings={n_strings} stringsdict={n_sd} protected_slots=ok setup_copy=ok")
    return 0


def run_check(args: argparse.Namespace) -> int:
    hashes_before = snapshot_committed_hashes(ROOT)
    ps_failures = check_protected_slots(ROOT)
    if ps_failures:
        print("protected_slots failures:", file=sys.stderr)
        for line in ps_failures:
            print(f"  {line}", file=sys.stderr)
        if args.strict:
            return 1

    if not args.skip_build:
        subprocess.run(["swift", "build", "--build-tests"], cwd=ROOT, check=True)
    bin_path = Path(
        subprocess.check_output(["swift", "build", "--show-bin-path"], cwd=ROOT, text=True).strip()
    )
    platform_path = Path(
        subprocess.check_output(["xcrun", "--show-sdk-platform-path"], text=True).strip()
    )
    helper = resolve_testing_helper()

    stage_root = Path(tempfile.mkdtemp(prefix="journal-pseudo-"))
    png_dir = Path(args.render_dir).resolve() if args.render_dir else stage_root / "pngs"
    png_dir.mkdir(parents=True, exist_ok=True)
    report_path = Path(args.report).resolve() if args.report else stage_root / "pseudo-locale-report.json"

    try:
        staged_xctest, bundle_counts = stage_pseudo_xctest(bin_path, stage_root)
        staged_setup_copy = stage_pseudo_setup_copy(ROOT, stage_root)
        exec_name = staged_xctest.stem
        env = os.environ.copy()
        env["SOLSTONE_PSEUDO_LOCALE"] = "1"
        env["SOLSTONE_PSEUDO_LOCALE_REPORT"] = str(report_path)
        env["SOLSTONE_PSEUDO_LOCALE_PNG_DIR"] = str(png_dir)
        env["SOLSTONE_PSEUDO_LOCALE_SETUP_COPY"] = str(staged_setup_copy)
        framework_paths = [
            str(platform_path / "Developer/Library/Frameworks"),
            str(bin_path),
            str(bin_path / "PackageFrameworks"),
        ]
        sparkle = bin_path / "Sparkle.framework"
        if sparkle.is_dir():
            framework_paths.insert(0, str(sparkle.parent))
        env["DYLD_FRAMEWORK_PATH"] = ":".join(dict.fromkeys(framework_paths))
        env["DYLD_LIBRARY_PATH"] = ":".join(
            dict.fromkeys([str(platform_path / "Developer/usr/lib"), str(bin_path)])
        )

        cmd = [
            str(helper),
            "--test-bundle-path",
            str(staged_xctest / "Contents/MacOS" / exec_name),
            "--testing-library",
            "swift-testing",
            "--filter",
            "PseudoLocaleTests",
        ]
        result = subprocess.run(cmd, cwd=ROOT, env=env, check=False)
        if result.returncode != 0:
            print(f"error: pseudo-locale test runner exited {result.returncode}", file=sys.stderr)
            return result.returncode

        if not report_path.is_file():
            print(f"error: expected report not written at {report_path}", file=sys.stderr)
            return 1

        hashes_after = snapshot_committed_hashes(ROOT)
        if hashes_before != hashes_after:
            print("error: pseudo-locale mutated committed localization or lock files!", file=sys.stderr)
            return 1

        report = json.loads(report_path.read_text(encoding="utf-8"))
        entries = report.get("entries", [])
        scenarios = set(report.get("scenarios", []))
        renders = report.get("renders", [])
        canaries = report.get("canaries", {})

        bad_canaries = sorted(k for k in CANARY_KEYS if not canaries.get(k, False))
        missing_scenarios = sorted(REQUIRED_SCENARIOS - scenarios)
        violations: list[dict[str, object]] = []
        for entry in entries:
            scope = entry.get("scope", "ui")
            text = entry.get("text", "")
            unbalanced = check_unbalanced_brackets(text)
            hits = find_unbracketed_hits(text, scope=scope)
            if unbalanced or hits:
                violations.append({
                    "id": entry.get("id", "?"),
                    "scope": scope,
                    "unbalanced": unbalanced,
                    "hits": hits,
                    "text": text,
                })

        summary = {
            "bundles": bundle_counts,
            "entries": len(entries),
            "scenarios": len(scenarios),
            "renders": len(renders),
            "bad_canaries": bad_canaries,
            "missing_scenarios": missing_scenarios,
            "protected_slot_failures": ps_failures,
            "violations": violations,
            "png_dir": str(png_dir),
            "report_path": str(report_path),
            "committed_files_unchanged": hashes_before == hashes_after,
        }
        print(
            f"pseudo-locale: bundles={len(bundle_counts)} entries={len(entries)} "
            f"scenarios={len(scenarios)} renders={len(renders)} "
            f"bad_canaries={len(bad_canaries)} missing_scenarios={len(missing_scenarios)} "
            f"protected_slot_failures={len(ps_failures)} violations={len(violations)}"
        )
        print(f"report: {report_path}")
        print(f"renders: {png_dir}")

        if bad_canaries:
            print("error: failed en-XA canaries: " + ", ".join(bad_canaries), file=sys.stderr)
        if missing_scenarios:
            print("error: missing required scenarios: " + ", ".join(missing_scenarios), file=sys.stderr)
        if len(entries) < MIN_TOTAL_ENTRIES:
            print(f"error: too few entries ({len(entries)} < {MIN_TOTAL_ENTRIES})", file=sys.stderr)
        if len(renders) < MIN_RENDER_COUNT:
            print(f"error: too few rendered views ({len(renders)} < {MIN_RENDER_COUNT})", file=sys.stderr)
        for v in violations[:100]:
            flag = "UNBALANCED " if v["unbalanced"] else ""
            print(f"  {flag}UNBRACKETED [{v['scope']}] {v['id']}: {v['hits']} -> {v['text']!r}", file=sys.stderr)
        if len(violations) > 100:
            print(f"  ... ({len(violations) - 100} more violations; see {report_path})", file=sys.stderr)

        failed = (
            bool(bad_canaries)
            or bool(missing_scenarios)
            or len(entries) < MIN_TOTAL_ENTRIES
            or len(renders) < MIN_RENDER_COUNT
            or (args.strict and (bool(violations) or bool(ps_failures)))
        )
        if args.json_out:
            Path(args.json_out).write_text(json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        return 1 if failed else 0
    finally:
        if not args.keep_stage and not args.render_dir and not args.report:
            shutil.rmtree(stage_root, ignore_errors=True)
        elif not args.keep_stage:
            for item in stage_root.glob("*.xctest"):
                shutil.rmtree(item, ignore_errors=True)
            setup_tmp = stage_root / "setup-copy-en-XA.json"
            if setup_tmp.exists():
                setup_tmp.unlink()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--strict", action="store_true", help="Fail on any unallowlisted unbracketed run, unbalanced brackets, or protected-slot mutation.")
    parser.add_argument("--skip-build", action="store_true", help="Reuse already-built test bundle.")
    parser.add_argument("--render-dir", help="Directory to retain rendered en-XA PNG screenshots.")
    parser.add_argument("--report", help="Path to write raw pseudo-locale report JSON.")
    parser.add_argument("--json-out", help="Path to write summary JSON with violations.")
    parser.add_argument("--keep-stage", action="store_true", help="Keep staged xctest directory for inspection.")
    parser.add_argument("--self-test", action="store_true", help="Run offline Python self-test over committed en-US resources.")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    return run_check(args)


if __name__ == "__main__":
    raise SystemExit(main())

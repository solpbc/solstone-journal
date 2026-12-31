#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Zero-browser dev/test-only en-XA pseudo-locale gate for the Convey web
dashboard (`i18n/catalog/`), all `APP_REGISTRY` views, `agents`, and `/init`.

(a) Verifies every key in `i18n/catalog/source/en-US.ftl` with pre-interpolation
    bracketed vowel-expanded en-XA wrapping, balanced brackets, protected_slots
    survival, plural branch divergence canaries, risk=(legal|statutory|consent|payment)
    source-lock integrity, and minimum entry floors.
(b) Stages a throwaway en-XA copy of `i18n/generated/window/` (classic `api.js`
    strictly ASCII + raw-deflate `en-US.ftl.deflate` + `en-US.ftl`).
(c) Runs `core/crates/solstone-core-convey-shell/tests/pseudo_locale_web_dom.mjs`
    via Node across shell chrome, copy tables, all 26 `APP_REGISTRY` views,
    `agents`, `/init`, non-default Fluent select branches, and dynamic JS state
    probes (failing on `unhandledRejection`).
(d) Unless `--skip-rust`, builds and runs the dev/test-only release-guarded
    `SOLSTONE_PSEUDO_WINDOW_CATALOG_DIR` seam tests in `solstone-core-window-catalog`
    and `solstone-core-convey-shell` inside a dedicated `CARGO_TARGET_DIR`.

Committed `i18n/catalog/` and `i18n/generated/window/` files stay byte-unchanged.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import zlib

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

import pseudo_locale_cli_win as shared  # noqa: E402

ROOT = SCRIPT_DIR.parent

MIN_CATALOG_COUNT = 13500
MIN_VIEWS_COVERED = 28  # 26 APP_REGISTRY + agents + init
MIN_DOM_ENTRIES = 400
MIN_DOM_SCENARIOS = 40

WEB_ALLOWED_PHRASES = (
    "solstone.me",
    "solstone.app",
    "sol pbc",
    "solstone journal lock reset",
    "Lunch Money",
)

# Strictly technical acronyms, canonical third-party names, format tokens, and
# synthetic fixture identities owned by pseudo_locale_web_dom.mjs. Common
# English UI words MUST NEVER appear here.
WEB_ALLOWED_TOKENS = frozenset({
    "solstone",
    "vit",
    "URL",
    "URLs",
    "URI",
    "PDF",
    "PDFs",
    "CSV",
    "JSON",
    "JSONL",
    "XML",
    "HTML",
    "CSS",
    "SVG",
    "PNG",
    "JPG",
    "JPEG",
    "WEBP",
    "HEIC",
    "MP3",
    "MP4",
    "WAV",
    "M4A",
    "ZIP",
    "SQL",
    "SQLite",
    "HTTP",
    "HTTPS",
    "DNS",
    "TLS",
    "IP",
    "IPv4",
    "IPv6",
    "LAN",
    "QR",
    "API",
    "BYO",
    "CLI",
    "MCP",
    "OAuth",
    "OIDC",
    "PDS",
    "DID",
    "DIDs",
    "PLC",
    "AT",
    "ATProto",
    "DASL",
    "RSS",
    "IMAP",
    "SMTP",
    "PIN",
    "ID",
    "IDs",
    "UUID",
    "UTC",
    "GMT",
    "ISO",
    "RFC",
    "ASCII",
    "UTF-8",
    "GPU",
    "GPUs",
    "CPU",
    "RAM",
    "VRAM",
    "KB",
    "MB",
    "GB",
    "TB",
    "KiB",
    "MiB",
    "GiB",
    "Hz",
    "kHz",
    "ms",
    "px",
    "bps",
    "kbps",
    "Mbps",
    "ARM",
    "arm64",
    "aarch64",
    "x86_64",
    "x86",
    "CUDA",
    "Vulkan",
    "CoreML",
    "Metal",
    "OCR",
    "VAD",
    "STT",
    "LLM",
    "AI",
    "EXIF",
    "GPS",
    "HRV",
    "BPM",
    "OS",
    "macOS",
    "iOS",
    "Android",
    "Windows",
    "Linux",
    "WebView2",
    "Chrome",
    "Chromium",
    "Firefox",
    "Safari",
    "Bluesky",
    "Claude",
    "ChatGPT",
    "OpenAI",
    "Anthropic",
    "Gemini",
    "Google",
    "Apple",
    "Strava",
    "Oura",
    "Garmin",
    "Granola",
    "Plaud",
    "Gmail",
    "Slack",
    "Discord",
    "Spotify",
    "Notion",
    "Obsidian",
    "GitHub",
    "Microsoft",
    "Edge",
    "Mozilla",
    "Tailscale",
    "Cloudflare",
    "Stripe",
    "S3",
    "B2",
    "AGPL",
    "SPDX",
    "solstone.me",
    "solstone.app",
    "link.solstone.app",
    "go.solstone.app",
    "support.solstone.app",
    "services.solstone.app",
    "updates.solstone.app",
    "support@solstone.app",
    "security@solpbc.org",
    # Synthetic fixture tokens owned by pseudo_locale_web_dom.mjs.
    "FxOwner",
    "FxHost",
    "FxJournal",
    "FxPeer",
    "FxDevice",
    "FxFolder",
    "FxAgent",
    "FxSource",
    "FxMarkAlpha",
    "FxMarkBeta",
    "fx-arg-1",
    "fx-err-01",
    "fx-reason-alpha",
    "fx-device-1",
    "fx-peer-1",
    "fx-source-1",
    "fx-id-1",
    "fx-sub-1",
    "fx-key-1",
    "fx-cid-1",
    "fx-email@example.test",
    "example.test",
})

WEB_SCOPED_ALLOWED_TOKENS = {
    "template_attr": frozenset({"YYYY-MM-DD", "HH:MM", "yyyy-mm-dd"}),
    "code_literal": frozenset({
        "solstone", "journal", "lock", "reset", "setup", "status", "doctor",
        "up", "down", "open", "mcp", "install-models", "SOLSTONE_JOURNAL",
        "systemctl", "user", "stop", "start", "solstone-linux", "confirm",
        "pairing-link.txt", "install-provider", "parakeet",
    }),
    "shortcut": frozenset({"Cmd", "Ctrl", "Shift", "Alt", "Esc", "Enter", "Tab", "P", "K"}),
    "placeholder_example": frozenset({
        "name@example.com", "alice.bsky.social", "example.com", "bsky.social",
        "work@company.com", "personal@example.com", "America/New_York",
        "192.168.1.10", "localhost", "127.0.0.1", "8080", "5015",
    }),
    # Explicit filenames and third-party model identifiers that intentionally
    # remain verbatim in English. Multi-word OS UI menu titles stay whole-phrase
    # in WEB_SCOPED_ALLOWED_PHRASES below (never word-split).
    "network_os_copy": frozenset({
        "solstone-core.exe", "pairing-link.txt",
    }),
    "settings_identifiers": frozenset({
        "Parakeet", "TDT", "parakeet-cpp", "parakeet.cpp", "NVIDIA",
        "CC-BY-4.0", "THIRD_PARTY_NOTICES.md", "updates.solstone.app",
        "she/her/hers/herself", "he/him/his/himself", "they/them/their/themselves",
        "ze/zir/zirs/zirself", "xe/xem/xyrs/xemself", "it/its/its/itself",
    }),
}

WEB_SCOPED_ALLOWED_PHRASES = {
    "network_os_copy": (
        "Windows Defender Firewall with Advanced Security",
        "Windows Defender Firewall",
        "Firewall & network protection",
        "Allow an app through firewall",
        "Windows Security",
        "Inbound Rules",
    ),
    "ui": (
        "Shift+P",
    ),
}

SCOPED_PHRASE_RES = {
    scope: tuple(
        re.compile(r"(?<![A-Za-z])" + re.escape(p) + r"(?![A-Za-z])")
        for p in phrases
    )
    for scope, phrases in WEB_SCOPED_ALLOWED_PHRASES.items()
}

# Only genuine non-agreeing plural hooks may be listed here, with rationale.
WEB_PLURAL_DIVERGENCE_EXEMPTIONS: dict[str, str] = {
    "catalog:journal.window.agents.memory.see.all.count": "Invariant button `see all { $count }`.",
    "catalog:journal.window.agents.pair.code.expiry.minutes": "Abbreviated unit `min.` is invariant.",
    "catalog:journal.window.body.workout.strava.additional.count": "Invariant label `more from Strava · { $count }`.",
    "catalog:journal.window.health.schedule.summary.next": "Invariant `{ $count } scheduled · next { $when }`.",
    "catalog:journal.window.home.briefing.late.hour.count": "Abbreviated unit `h` is invariant.",
    "catalog:journal.window.home.night.gap.additional": "Invariant `…and { $count } more didn't finish.`.",
    "catalog:journal.window.notifications.today.count": "Invariant header `notifications · { $count }`.",
    "catalog:journal.window.settings.garmin.runs.summary": "Invariant heading `sync runs ({ $count })`.",
    "catalog:journal.window.settings.removal.history.group.speakers.count": "Invariant phrase `what your journal keeps about voices`.",
    "catalog:journal.window.shared.console.link.unread.count": "Invariant `system messages, { $count } unread`.",
    "catalog:journal.window.transcripts.signals.calendar.repeated": "Multiplier `{ $visits }x` is invariant.",
}

INVARIANT_PLURAL_RE = re.compile(
    r"^(?:"
    r"[^A-Za-z]*\{ \$[a-z_]+ \}\s*(?:min|sec|hr|h|m|s|more\.?|selected|skipped|pending|processed|active|running|queued|waiting|retrying|cached|failed|copied|created|errored|merged|held back, not added|more held back|left out|unavailable|still to save|left to save|waiting to process|waiting for processing|waiting for permission|waiting for segments|could not be checked|to review|connected|kept|hidden on this day|scheduled|min ago|missing with no deletion record|unread in your journal|updated|removed|left|purged|total|with originals removed|held · [^{]*|held — [^{]*|seen \{ \$visits \}x)"
    r"|(?:and |at least |\+|showing |try |checking |mark |marked |hide |merge |keep |select |select all |erased |moved |recovered |merging… 0 of )\{ \$[a-z_]+ \}(?:\s+(?:of\s+\{ \$[a-z_]+ \}(?:\s+(?:to the trash|saved to try again\.|shown))?…?|more|selected|kept|left|ready|total|shown|loaded|hidden|separate|on this page|shown read|read\. newer arrivals stay unread\.|again|now))?\.?"
    r"|[^{]*:\s*\{ \$[a-z_]+ \}(?:\s*(?:min|sec|hr|h|m|s|%)|(?:\s*·\s*[^{]*:\s*\{ \$[a-z_]+ \})|(?:;\s*and\s+\{ \$[a-z_]+ \}\s+more))?\.?"
    r"|[^{]*\(\+?\{ \$[a-z_]+ \}(?: (?:more|queued|left|total|new|of \{ \$[a-z_]+ \} shown))?\)(?:\s*→)?\.?"
    r"|\{ \$[a-z_]+ \}\s+of\s+\{ \$[a-z_]+ \}\s+saved to try again\."
    r"|\{ \$[a-z_]+ \}\s+held\s*·\s*\{ \$[a-z_]+ \}review in status\{ \$[a-z_]+ \}"
    r"|[^A-Za-z]*\{ \$[a-z_]+ \}\s+(?:from shared events only|what your journal keeps about voices|more from Strava(?:\s*·\s*\{ \$[a-z_]+ \})?|more in body)"
    # These labels use English past forms, modifiers or fragments with no counted noun.
    r"|show \{ \$count \} more"
    r"|\{ \$count \} (?:unread|removed from search|updated in search)"
    r"|\{ \$number_start \}\{ \$count \}\{ \$number_end \} (?:nothing matched|couldn't complete|refused|already stored|served|stored)"
    r"|\{ \$names \} that came up in the same entries"
    r"|\{ \$got \} from them|\{ \$sent \} shared"
    r")$",
    re.I,
)

PHRASE_RES = tuple(
    re.compile(r"(?<![A-Za-z])" + re.escape(p) + r"(?![A-Za-z])")
    for p in WEB_ALLOWED_PHRASES
)


def find_web_unbracketed_hits(
    text: str,
    scope: str = "ui",
    extra_allowed: frozenset[str] = frozenset(),
) -> list[str]:
    stripped = shared.strip_bracketed(text)
    stripped = re.sub(r"https?://[^\s,);>\"']+", " ", stripped)
    stripped = re.sub(r"[^\s@<>]+@(?:solstone\.app|solpbc\.org|example\.test|company\.com|example\.com)", " ", stripped)
    stripped = re.sub(r"\b(?:updates|link|go|support|services)\.solstone\.app\b", " ", stripped)
    stripped = re.sub(r"/app/[a-z0-9_/-]*", " ", stripped)
    stripped = re.sub(r"/api/[a-z0-9_/-]*", " ", stripped)
    stripped = re.sub(r"#[0-9a-fA-F]{6}\b", " ", stripped)
    for rx in PHRASE_RES:
        stripped = rx.sub(" ", stripped)
    for rx in SCOPED_PHRASE_RES.get(scope, ()):
        stripped = rx.sub(" ", stripped)
    scoped = WEB_SCOPED_ALLOWED_TOKENS.get(scope, frozenset())

    hits: list[str] = []
    for match in shared.ASCII_WORD_RE.finditer(stripped):
        token = match.group(0).strip(".,:;!?()[]{}\"'`<>|=+*&^%$#@~\\")
        if not token:
            continue
        if token in WEB_ALLOWED_TOKENS or token in scoped or token in extra_allowed:
            continue
        if re.fullmatch(r"v?\d+(?:\.\d+)+(?:-[A-Za-z0-9.]+)?", token):
            continue
        if re.fullmatch(r"\d+[smhd]?", token):
            continue
        # Single uppercase/lowercase UI symbols (e.g. multiplication sign / ellipsis handled elsewhere;
        # keep single ASCII letters flagged except inside shortcut scope).
        hits.append(token)
    return hits


def check_web_plural_divergence(messages: dict[str, str]) -> list[str]:
    failures: list[str] = []
    block_re = re.compile(r"\[one\]\s*([^\n]+)\n\s*\*\[other\]\s*([^\n]+)")
    for msg_id, raw in sorted(messages.items()):
        if "->" not in raw or "[one]" not in raw or "[other]" not in raw:
            continue
        key = f"catalog:{msg_id}"
        if key in WEB_PLURAL_DIVERGENCE_EXEMPTIONS:
            continue
        # Multi-select matrices (e.g. `$total_quantity` x `$done_quantity`) hold
        # inner bare/matrix hooks invariant in English while the outer selector
        # diverges. Verify at least one select block diverges across multi-select
        # messages, and check single-select messages strictly against INVARIANT_PLURAL_RE.
        matches = list(block_re.finditer(raw))
        if not matches:
            continue
        if raw.count("->") > 1:
            unique_leaves = {
                re.sub(r"\s+", " ", g).strip()
                for m in matches
                for g in m.groups()
            }
            if len(unique_leaves) <= 1:
                one_tpl = next(iter(unique_leaves))
                if not re.fullmatch(r"\{ \$[a-z_]+ \}", one_tpl) and not INVARIANT_PLURAL_RE.match(one_tpl):
                    failures.append(f"{key}: all [one]/[other] branches identical: {one_tpl!r}")
            continue
        one_tpl = re.sub(r"\s+", " ", matches[0].group(1)).strip()
        other_tpl = re.sub(r"\s+", " ", matches[0].group(2)).strip()
        if one_tpl == other_tpl:
            if INVARIANT_PLURAL_RE.match(one_tpl):
                continue
            failures.append(f"{key}: [one] and [other] are identical: {one_tpl!r}")
    return failures


def check_web_slots_and_risk(root: Path, messages: dict[str, str]) -> tuple[list[str], list[str], dict[str, int]]:
    meta_dir = root / "i18n/catalog/meta"
    lock_path = root / "i18n/catalog/source-lock.json"
    lock_data = json.loads(lock_path.read_text(encoding="utf-8"))
    lock_map = {entry["id"]: entry["source"] for entry in lock_data["sources" if lock_data["lock_version"] == 2 else "messages"]}

    slot_failures: list[str] = []
    risk_failures: list[str] = []
    risk_counts: dict[str, int] = {
        "routine": 0,
        "consent": 0,
        "legal": 0,
        "statutory": 0,
        "payment": 0,
        "other": 0,
    }

    for meta_path in sorted(meta_dir.glob("*.json")):
        meta = json.loads(meta_path.read_text(encoding="utf-8"))
        msg_id = meta_path.stem
        risk = meta.get("risk", "routine")
        if risk in risk_counts:
            risk_counts[risk] += 1
        else:
            risk_counts["other"] += 1

        if risk in ("legal", "statutory", "consent", "payment"):
            meta_rev = meta.get("source_revision")
            lock_rev = lock_map.get(msg_id)
            if not meta_rev or meta_rev != lock_rev:
                risk_failures.append(
                    f"catalog:{msg_id}: risk={risk} source_revision mismatch "
                    f"(meta={meta_rev!r}, lock={lock_rev!r})"
                )

        slots = [s for s in meta.get("protected_slots", []) if s.get("kind") != "whitespace"]
        if not slots:
            continue
        source = messages.get(msg_id)
        if source is None:
            slot_failures.append(f"catalog:{msg_id}: missing from en-US.ftl")
            continue
        xa = shared.transform_fluent_pattern(source)
        for slot in slots:
            name = slot.get("name", "")
            val = slot.get("value", "")
            token = f"{{ ${name} }}" if name else ""
            if token and token in source:
                if source.count(token) != xa.count(token):
                    slot_failures.append(
                        f"catalog:{msg_id}: protected slot placeholder {token} altered in {xa!r}"
                    )
            elif val and val in source and val not in xa:
                slot_failures.append(
                    f"catalog:{msg_id}: protected slot {name}={val!r} mutated in {xa!r}"
                )
    return slot_failures, risk_failures, risk_counts


def snapshot_committed_hashes(root: Path) -> dict[str, str]:
    hashes: dict[str, str] = {}
    for sub in ("i18n/catalog", "i18n/generated/window"):
        base = root / sub
        if not base.is_dir():
            continue
        for path in sorted(p for p in base.rglob("*") if p.is_file()):
            hashes[str(path.relative_to(root))] = hashlib.sha256(path.read_bytes()).hexdigest()
    return hashes


def stage_window_pseudo_bundle(root: Path, stage_dir: Path) -> tuple[Path, Path, int, int]:
    """Copy `i18n/generated/window` and transform only `en-US` in both rust and classic targets."""
    src_root = root / "i18n/generated/window"
    out_root = stage_dir / "window"
    shutil.copytree(src_root, out_root)

    rust_dir = out_root / "rust/journal-window"
    en_ftl_path = rust_dir / "en-US.ftl"
    en_deflate_path = rust_dir / "en-US.ftl.deflate"
    en_ftl = en_ftl_path.read_text(encoding="utf-8")
    xa_ftl, raw_count = shared.transform_ftl_document(en_ftl)
    en_ftl_path.write_text(xa_ftl, encoding="utf-8")

    compact_ftl = zlib.decompress(en_deflate_path.read_bytes(), -15).decode("utf-8")
    xa_compact, compact_count = shared.transform_ftl_document(compact_ftl)
    if raw_count != compact_count:
        raise RuntimeError(f"window Rust FTL count mismatch: raw={raw_count} compact={compact_count}")
    comp = zlib.compressobj(9, zlib.DEFLATED, -15)
    en_deflate_path.write_bytes(comp.compress(xa_compact.encode("utf-8")) + comp.flush())

    classic_js_path = out_root / "classic/journal-window/locales/en-US.js"
    js_text = classic_js_path.read_text(encoding="utf-8")
    match = re.search(r'\["en-US"\] = ("(?:\\.|[^"\\])*");\n', js_text)
    if not match:
        raise RuntimeError("could not locate embedded en-US FTL bundle in classic journal-window en-US.js")
    classic_en_ftl = json.loads(match.group(1))
    xa_classic, classic_count = shared.transform_ftl_document(classic_en_ftl)
    xa_literal = json.dumps(xa_classic, ensure_ascii=True)
    out_js = js_text[:match.start(1)] + xa_literal + js_text[match.end(1):]
    if not out_js.isascii():
        raise RuntimeError("staged classic journal-window en-US.js must remain strictly ASCII")
    classic_js_path.write_bytes(out_js.encode("ascii"))

    return out_root, classic_js_path.parent.parent / "api.js", compact_count, classic_count


def run_rust_seam_tests(root: Path, window_bundle_dir: Path) -> list[dict]:
    rust_target = os.environ.get("RUST_TARGET_DIR", str(root / "core/target"))
    pseudo_target = str(Path(rust_target) / "pseudo-locale-web")
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = pseudo_target
    env["SOLSTONE_PSEUDO_WINDOW_CATALOG_DIR"] = str(window_bundle_dir)
    env["LANG"] = "en_US.UTF-8"
    env["LC_ALL"] = "en_US.UTF-8"

    cases = [
        ("solstone-core-window-catalog", "pseudo_locale_window_renders_bracketed_with_fixed_marks"),
        ("solstone-core-convey-shell", "pseudo_locale_window_shell_assets_and_tables_are_bracketed"),
    ]
    violations: list[dict] = []
    for pkg, test_name in cases:
        cmd = [
            "cargo", "test",
            "--manifest-path", str(root / "core/Cargo.toml"),
            "-p", pkg,
            "--lib",
            "--locked",
            "--offline",
            "--", test_name,
        ]
        proc = subprocess.run(cmd, cwd=root, env=env, capture_output=True, text=True, check=False)
        combined = proc.stdout + "\n" + proc.stderr
        if proc.returncode != 0 or "test result: ok. 1 passed" not in proc.stdout:
            violations.append({
                "id": f"rust:{pkg}:{test_name}",
                "scope": "rust_seam",
                "unbalanced": False,
                "hits": [f"exit={proc.returncode}"],
                "text": f"STDOUT:\n{proc.stdout[-800:]}\nSTDERR:\n{proc.stderr[-600:]}",
            })
    return violations


def self_test() -> int:
    # 1. Pre-interpolation wrapping & vowel expansion.
    sample = shared.transform_fluent_pattern("no answer: { $reason }")
    assert sample == "⟦nöö åånswéér:⟧ { $reason }", f"unexpected: {sample!r}"
    assert find_web_unbracketed_hits(sample.replace("{ $reason }", "execution")) == ["execution"]
    assert find_web_unbracketed_hits(sample.replace("{ $reason }", "⟦rééååsöön⟧")) == []

    # 2. Space-emitting strip_bracketed prevents token fusion.
    fused = "⟦åå⟧WORD⟦bb⟧"
    assert shared.strip_bracketed(fused) == " WORD ", f"fusion bug: {shared.strip_bracketed(fused)!r}"
    assert find_web_unbracketed_hits(fused) == ["WORD"], f"fused token missed: {fused!r}"

    # 3. Fixed marks remain verbatim inside brackets.
    brand = shared.transform_fluent_pattern("the solstone app by sol pbc at https://solstone.me")
    assert "solstone" in brand and "sol pbc" in brand and "https://solstone.me" in brand, brand
    assert brand.startswith("⟦") and brand.endswith("⟧"), brand

    # 4. Zero common English UI words or unknown wire tokens in global allowlist.
    for word in (
        "status", "unavailable", "running", "journal", "home", "local", "enter",
        "name", "devices", "loading", "bytes", "unknown", "failed", "error",
        "cancel", "close", "switch", "backup", "startup", "updates", "connecting",
        "reason", "stored", "served", "refused", "saving", "saved", "forgetting",
        "wire_unknown_net", "undefined",
    ):
        assert find_web_unbracketed_hits(word) == [word], f"word leaked into allowlist: {word}"

    # 5. Catalog-wide transformation, protected_slots, and risk lock check.
    src = ROOT / "i18n/catalog/source/en-US.ftl"
    msgs = shared.parse_ftl_messages(src.read_text(encoding="utf-8"))
    assert len(msgs) >= MIN_CATALOG_COUNT, f"catalog: {len(msgs)} < {MIN_CATALOG_COUNT}"
    for mid, pat in msgs.items():
        xa = shared.transform_fluent_pattern(pat)
        assert not shared.check_unbalanced_brackets(xa), f"catalog:{mid} unbalanced: {xa!r}"
    slot_fail, risk_fail, risk_counts = check_web_slots_and_risk(ROOT, msgs)
    assert not slot_fail, f"protected_slots failures: {slot_fail[:10]}"
    assert not risk_fail, f"risk integrity failures: {risk_fail[:10]}"

    # 6. Confirm plural divergence canary detects identical [one]/[other] branches.
    bad_plural = check_web_plural_divergence(
        {"fx.services": "{ $count ->\n    [one] { $count } needs attention\n   *[other] { $count } needs attention\n}"}
    )
    assert len(bad_plural) == 1, f"plural canary failed: {bad_plural}"

    # A counted noun still needs distinct branches even after an invariant prefix.
    sample = "{ $count ->\n    [one] show { $count } more\n   *[other] show { $count } more\n}"
    assert not check_web_plural_divergence({"fx.more": sample})
    assert check_web_plural_divergence({"fx.more": sample.replace("more", "more result")})

    print(
        f"pseudo-locale-web self-test ok: catalog={len(msgs)} "
        f"risk={risk_counts} protected_slots=ok risk_lock=ok"
    )
    return 0


def run_check(args: argparse.Namespace) -> int:
    hashes_before = snapshot_committed_hashes(ROOT)
    stage_dir = Path(tempfile.mkdtemp(prefix="solstone-pseudo-web-"))
    plural_failures: list[str] = []
    slot_failures: list[str] = []
    risk_failures: list[str] = []
    dom_violations: list[dict] = []
    rust_violations: list[dict] = []

    try:
        # (a) Catalog-wide transform, protected slots, plural divergence, risk lock.
        src = ROOT / "i18n/catalog/source/en-US.ftl"
        msgs = shared.parse_ftl_messages(src.read_text(encoding="utf-8"))
        catalog_count = len(msgs)
        if catalog_count < MIN_CATALOG_COUNT:
            print(f"error: catalog entry count {catalog_count} < {MIN_CATALOG_COUNT}", file=sys.stderr)
            return 1
        for mid, pat in msgs.items():
            xa = shared.transform_fluent_pattern(pat)
            if shared.check_unbalanced_brackets(xa):
                slot_failures.append(f"catalog:{mid}: unbalanced brackets in {xa!r}")
        plural_failures.extend(check_web_plural_divergence(msgs))
        s_fail, r_fail, risk_counts = check_web_slots_and_risk(ROOT, msgs)
        slot_failures.extend(s_fail)
        risk_failures.extend(r_fail)

        # (b) Stage throwaway en-XA window bundle (rust + classic ASCII).
        window_bundle_dir, classic_js_path, rust_count, classic_count = stage_window_pseudo_bundle(
            ROOT, stage_dir
        )

        # (c) Run Node DOM sweep over shell, copy tables, all 26 registry views + agents + /init.
        dom_report_path = stage_dir / "dom-report.json"
        dom_script = ROOT / "core/crates/solstone-core-convey-shell/tests/pseudo_locale_web_dom.mjs"
        dom_proc = subprocess.run(
            [
                "node", str(dom_script),
                "--bundle", str(classic_js_path),
                "--report", str(dom_report_path),
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=120,
            check=False,
        )
        if dom_proc.returncode != 0:
            print(f"error: DOM pseudo-locale runner exited {dom_proc.returncode}", file=sys.stderr)
            print(dom_proc.stdout, file=sys.stderr)
            print(dom_proc.stderr, file=sys.stderr)
            return 1
        dom_report = json.loads(dom_report_path.read_text(encoding="utf-8"))
        dom_entries = dom_report.get("entries", [])
        dom_scenarios = set(dom_report.get("scenarios", []))
        views_covered = set(dom_report.get("views", []))
        dom_canaries = dom_report.get("canaries", {})
        unhandled = dom_report.get("unhandled_rejections", [])
        if unhandled:
            for item in unhandled:
                dom_violations.append({
                    "id": "unhandledRejection",
                    "scope": "runtime",
                    "unbalanced": False,
                    "hits": ["unhandledRejection"],
                    "text": str(item)[:400],
                })
        for entry in dom_entries:
            scope = entry.get("scope", "ui")
            entry_id = entry.get("id", "?")
            text = entry.get("text", "")
            unbalanced = shared.check_unbalanced_brackets(text)
            hits = find_web_unbracketed_hits(text, scope=scope)
            if unbalanced or hits:
                dom_violations.append({
                    "id": entry_id,
                    "scope": scope,
                    "unbalanced": unbalanced,
                    "hits": hits,
                    "text": text[:400],
                })

        # (d) Release-guarded Rust seam tests.
        if not args.skip_rust:
            rust_violations = run_rust_seam_tests(ROOT, window_bundle_dir)

        hashes_after = snapshot_committed_hashes(ROOT)
        unchanged = hashes_before == hashes_after
        bad_canaries = sorted(
            k for k in ("window_bundle", "select_branches", "arg_token_roundtrip", "views_complete")
            if not dom_canaries.get(k)
        )

        print(
            f"pseudo-locale-web: catalog={catalog_count} "
            f"rust_bundle={rust_count} classic_bundle={classic_count} "
            f"views={len(views_covered)} dom_entries={len(dom_entries)} "
            f"dom_scenarios={len(dom_scenarios)} "
            f"plural_failures={len(plural_failures)} slot_failures={len(slot_failures)} "
            f"risk_failures={len(risk_failures)} dom_violations={len(dom_violations)} "
            f"rust_violations={len(rust_violations)} committed_unchanged={unchanged}"
        )

        if not unchanged:
            print("error: pseudo-locale-web mutated committed catalog or generated files!", file=sys.stderr)
        if bad_canaries:
            print("error: failed canaries: " + ", ".join(bad_canaries), file=sys.stderr)
        if len(views_covered) < MIN_VIEWS_COVERED:
            print(f"error: too few views covered ({len(views_covered)} < {MIN_VIEWS_COVERED})", file=sys.stderr)
        if len(dom_entries) < MIN_DOM_ENTRIES:
            print(f"error: too few DOM entries ({len(dom_entries)} < {MIN_DOM_ENTRIES})", file=sys.stderr)
        if len(dom_scenarios) < MIN_DOM_SCENARIOS:
            print(f"error: too few DOM scenarios ({len(dom_scenarios)} < {MIN_DOM_SCENARIOS})", file=sys.stderr)

        for label, items in (
            ("plural_failure", plural_failures),
            ("slot_failure", slot_failures),
            ("risk_failure", risk_failures),
        ):
            for item in items[:60]:
                print(f"  {label}: {item}", file=sys.stderr)

        for label, items in (("DOM", dom_violations), ("RUST", rust_violations)):
            for v in items[:150]:
                flag = "UNBALANCED " if v["unbalanced"] else ""
                print(
                    f"  {label} {flag}UNBRACKETED [{v['scope']}] {v['id']}: "
                    f"{v['hits']} -> {v['text']!r}",
                    file=sys.stderr,
                )
            if len(items) > 150:
                print(f"  ... ({len(items) - 150} more {label} violations)", file=sys.stderr)

        summary = {
            "catalog_count": catalog_count,
            "risk_counts": risk_counts,
            "rust_bundle_count": rust_count,
            "classic_bundle_count": classic_count,
            "views_covered": sorted(views_covered),
            "dom_entries": len(dom_entries),
            "dom_scenarios": sorted(dom_scenarios),
            "bad_canaries": bad_canaries,
            "plural_failures": plural_failures,
            "slot_failures": slot_failures,
            "risk_failures": risk_failures,
            "dom_violations": dom_violations,
            "rust_violations": rust_violations,
            "committed_unchanged": unchanged,
        }
        if args.json_out:
            Path(args.json_out).write_text(
                json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
            )

        hard_fail = (
            not unchanged
            or bool(bad_canaries)
            or len(views_covered) < MIN_VIEWS_COVERED
            or len(dom_entries) < MIN_DOM_ENTRIES
            or len(dom_scenarios) < MIN_DOM_SCENARIOS
        )
        strict_fail = (
            bool(plural_failures)
            or bool(slot_failures)
            or bool(risk_failures)
            or bool(dom_violations)
            or bool(rust_violations)
        )
        return 1 if (hard_fail or (args.strict and strict_fail)) else 0
    finally:
        if not args.keep_stage:
            shutil.rmtree(stage_dir, ignore_errors=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--strict", action="store_true", help="Fail on any violation.")
    parser.add_argument("--skip-rust", action="store_true", help="Skip Rust seam tests.")
    parser.add_argument("--json-out", help="Write JSON summary to path.")
    parser.add_argument("--keep-stage", action="store_true", help="Keep temporary staging directory.")
    parser.add_argument("--self-test", action="store_true", help="Run offline Python self-test.")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    return run_check(args)


if __name__ == "__main__":
    raise SystemExit(main())

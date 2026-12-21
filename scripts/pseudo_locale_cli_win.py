#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Zero-browser dev/test-only en-XA pseudo-locale gate for journal CLI,
Windows journal app, and push catalogs.

(a) Verifies every key in i18n/cli/, i18n/windows-app/, and i18n/push/ with
    pre-interpolation bracketed vowel-expanded en-XA wrapping, balanced
    brackets, protected_slots survival, plural branch divergence canaries,
    risk=legal/consent source-lock integrity, and minimum entry floors.
(b) Compiles a throwaway en-XA classic api.js bundle in a temp directory and
    runs core/crates/solstone-core-journal-app/tests/pseudo_locale_dom.mjs via
    Node across setup, home, location, run, devices, pairing, network, backup,
    startup, updates, error, and refusal states.
(c) Compiles a throwaway en-XA journal-cli deflated bundle into a dedicated
    CARGO_TARGET_DIR via SOLSTONE_PSEUDO_CLI_CATALOG_DIR and runs
    representative CLI commands plus failure/status/doctor/refusal probes
    against synthetic temporary SOLSTONE_JOURNAL and SOLSTONE_JOURNAL_SOCKET
    paths.

Committed i18n/{cli,windows-app,push}/ and i18n/generated/ files stay
byte-unchanged.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import socket
import subprocess
import sys
import tempfile
import zlib

ROOT = Path(__file__).resolve().parent.parent

VOWEL_MAP = str.maketrans({
    "a": "åå",
    "e": "éé",
    "i": "îî",
    "o": "öö",
    "u": "üü",
    "A": "ÅÅ",
    "E": "ÉÉ",
    "I": "ÎÎ",
    "O": "ÖÖ",
    "U": "ÜÜ",
})

# Fixed product marks, URLs, emails, and CLI/flag literals preserved verbatim
# inside ⟦...⟧ during pseudo-localization.
PROTECTED_INLINE_RE = re.compile(
    r"https?://[^\s,);>`\"']+"
    r"|[^\s@<>]+@solstone\.app"
    r"|`[^`]+`"
    r"|\bsolstone journal [a-z][a-z0-9-]*(?: [a-z][a-z0-9-]*)*"
    r"|--[A-Za-z][A-Za-z0-9-]*"
    r"|\bsolstone\.me\b"
    r"|\bsolstone\.app\b"
    r"|\bsol pbc\b"
    r"|\bsolstone\b"
    r"|\bvit\b",
    re.IGNORECASE,
)

# Common English UI words MUST NEVER appear here.
ALLOWED_PHRASES = (
    "solstone.me",
    "solstone.app",
    "sol pbc",
)

ALLOWED_TOKENS = frozenset({
    "solstone",
    "vit",
    "URL",
    "PDF",
    "HTTP",
    "HTTPS",
    "JSON",
    "JSONL",
    "MCP",
    "IP",
    "QR",
    "API",
    "BYO",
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
    "ms",
    "px",
    "arm64",
    "aarch64",
    "x86_64",
    "x86",
    "UTF-8",
    "Windows",
    "Linux",
    "Darwin",
    "macOS",
    "iOS",
    "Android",
    "CUDA",
    "Vulkan",
    "CoreML",
    "NVIDIA",
    "PNG",
    "WebView2",
    "Microsoft",
    "Edge",
    "Google",
    "ChatGPT",
    "PIN",
    "link.solstone.app",
    "support@solstone.app",
    "go.solstone.app",
    "updates.solstone.app",
    # Synthetic fixture identities owned by pseudo_locale_dom.mjs and CLI probes.
    "FxHost",
    "FxJournal",
    "FxAltJournal",
    "FxPhone",
    "FxLaptop",
    "FxPeer",
    "FxOwner",
    "FxDevice",
    "FxFolder",
    "FxAltFolder",
    "FxLib",
    "FxMarkWordAlpha",
    "FxMarkWordBeta",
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
    "fx-pair-link",
    "fx-reason-alpha",
    "fx-err-01",
    "fx-step-alpha",
    "fx-doctor-detail",
})

SCOPED_ALLOWED_TOKENS = {
    "dom_device_detail": frozenset({
        "Jan", "Feb", "Mar", "Apr", "May", "Jun",
        "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        "ago", "second", "seconds", "minute", "minutes",
        "hour", "hours", "day", "days", "week", "weeks",
        "month", "months", "year", "years", "yesterday",
    }),
    "dom_about": frozenset({
        "journal", "linux", "windows", "macos", "darwin", "amd64", "arm64", "x86_64", "aarch64",
    }),
    "dom_pairing_link": frozenset({
        "pair", "nonce",
    }),
    "dom_location_path": frozenset({
        "Users", "FxOwner", "journal", "alt", "tmp",
    }),
    "cli_json": frozenset({
        "platform", "memory", "disk", "gpu", "ram", "ced", "rfdetr",
        "linux", "windows", "darwin", "amd64", "arm64", "x86_64", "aarch64",
    }),
    "cli_help": frozenset({
        # Command and subcommand tokens in CLI usage/command listings.
        "solstone", "journal", "solstone-core",
        "open", "mcp", "status", "up", "down", "setup", "doctor",
        "path", "root", "init", "notify", "indexer", "about", "pds",
        "setup-copy", "lock", "reset", "archive", "export", "merge",
        "facet", "recovery", "retry", "stop", "check", "warm", "assets",
        "search", "counts", "agents", "coverage", "path-lookup",
        "classifications", "drain", "journal-path", "journal-config",
        "read", "commit", "speaker-transcript-write", "describe",
        "transcribe", "grab", "sense", "think", "install-models",
        "service", "logs", "follow", "version", "help", "usage",
        "config", "update", "link", "speakers", "entities", "import",
        "importer", "backup", "brain", "skills", "supervisor",
        "QUERY", "PATH", "PORT", "NAME", "DAY", "FACET", "AGENT",
        "STREAM", "BUCKET", "command", "args", "options",
    }),
    "cli_doctor": frozenset({
        # Internal doctor check identifiers printed in column 2 of `doctor --verbose`.
        "backup_status", "brain", "capture_health", "client_binding",
        "client_delivery_stall", "client_ingest_health", "client_transport_refusal",
        "config_dir_readable", "default_stt_ready", "device_day_listing",
        "directory_access", "disk_space", "facet_routing", "journal_caught_up",
        "journal_dir_writable", "journal_durability", "journal_sources_readable",
        "journal_sync", "launchd_stale_plist", "local_bin_solstone_reachable",
        "managed_wrapper", "orphan_segment_pdf", "parakeet_cpp_stt_ready",
        "search_index", "sense_dispatch", "service_identity", "service_running",
        "service_status", "skill_state", "speakers_analyze_installation",
        "storage_privacy", "supervisor_conflict", "task_pace",
        "task_queue_holds", "unretryable_transcribe_input", "vad_runtime_ready",
        # OS identifier emitted in doctor verbose platform summary.
        "linux", "windows", "macos", "darwin",
    }),
    "cli_status": frozenset({
        "SOLSTONE_JOURNAL", "default", "env", "config", "cwd",
        "linux", "windows", "macos", "darwin",
    }),
}

MIN_CATALOG_COUNTS = {
    "cli": 6300,
    "windows-app": 270,
    "push": 5,
}

# Simple plural messages whose [one] and [other] branches are intentionally
# identical in English because the selector governs a different noun than the
# pluralized noun in the sentence.
PLURAL_DIVERGENCE_EXEMPTIONS = {
    "cli:journal.cli.journal.archive.skipped.symlinks.more": (
        "$more selects the additional-count phrase; $count is always > MAX_SHOWN (plural links)."
    ),
}

# Machine-owned fields rendered inside CLI commands from non-i18n/cli sources
# (either i18n/catalog/ or shared installed-payload error strings). Tracked
# explicitly rather than adding common English words to ALLOWED_TOKENS.
EXTERNAL_SOURCE_FIELDS = {
    "core.check.json:ced.detail": "solstone-core-installed-payload::guidance::UNSUPPORTED_LOCATION",
    "core.doctor.json:search_index.detail": "i18n/catalog (solstone-core-system-health)",
    "core.doctor.json:brain.detail": "i18n/catalog (solstone-core-brain)",
}

# Dynamic CLI command/flag tokens accepted only inside cli_help usage text
# (derived from clap/argparse-style usage output, never in UI scopes).
CLI_HELP_EXTRA_TOKENS = frozenset({
    "app/agents/", "start", "schedule", "maintenance", "top", "health", "contract",
    "install-provider", "thinking", "settings", "streams", "segment", "journal-stats",
    "reprocess", "backfill-processing-records", "backfill-facet-ids", "depict",
    "facet-candidates", "cortex", "talent", "share", "experiences", "spl", "navigate",
    "heartbeat", "convey", "show", "verbose", "enable", "mode", "port", "INT", "variant",
    "auto", "cpu", "cuda", "coreml", "step-timeout-seconds", "dry-run", "jsonl", "explain",
    "skip-models", "skip-brain", "skip-skills", "skip-service", "skip-wrapper", "skip-path",
    "accept-existing-journal", "force", "clean-uninstall", "initial-start-at-sign-in",
    "on", "off", "title", "TITLE", "icon", "ICON", "Lucide", "mailbox", "event", "EVENT",
    "action", "ACTION", "app", "APP", "badge", "BADGE", "auto-dismiss", "AUTO_DISMISS",
    "no-dismiss", "message", "callosum", "debug", "json", "feature", "readiness", "create",
    "rebuild-edges", "rescan", "rescan-full", "rescan-file", "limit", "offset", "day",
    "day-from", "day-to", "agent", "stream", "time-bucket", "relax", "order", "relevance",
    "recency", "apply", "budget-seconds", "lock-timeout-ms", "expect", "fingerprint",
    "absent", "speaker-resolve", "accumulate-voiceprints", "write-owner-centroid",
    "rebuild-owner-centroid", "write-owner-candidate", "read-owner-candidate",
    "screen-owner-contamination", "clear-owner-candidate", "write-voiceprint",
    "remove-voiceprint", "backfill-voiceprint-last-seen", "write-stub-labels",
    "write-full-labels", "patch-labels", "restore-label-rows", "append-correction",
    "wipe-speaker-artifacts", "identify", "undo-identify", "bootstrap-voiceprints",
    "seed-from-imports", "merge-names", "backfill", "backfill-status", "local",
    "probe-nvidia", "plan", "connect", "install", "pins", "paths", "verify", "manifest",
    "inspect", "probe-binary", "run", "generate", "one-shot", "session", "max-in-flight",
    "refresh", "run-id", "ID", "expect-fingerprint", "SHA256", "expect-absent",
    "bundled-runtime-fingerprint", "prerequisite-renewal", "record-runtime-failure",
    "direct-port", "DIRECT_PORT", "no-daily", "no-convey", "no-cortex", "no-spl",
    "no-schedule", "since", "TIME", "grep", "PATTERN", "build", "all", "redo", "backend",
    "parakeet", "parakeet-cpp", "confidential", "audio_path", "name", "set-lane", "byo",
    "provider", "PROVIDER", "model", "MODEL", "cargo", "manifest-path", "core/Cargo.toml",
    "solstone-core-doctor", "bin", "SEGMENT", "SCREEN", "FRAME_ID", "out", "N",
    "h", "V", "v", "d", "c", "f", "p", "y",
})


# Per-entry technical slot literals emitted by specific doctor/check commands
# (compiler-protected slots or Rust slot tokens; scoped strictly to their entry IDs).
DOCTOR_ENTRY_TECHNICAL_PHRASES: dict[str, tuple[str, ...]] = {
    "core.check.text:stdout": ("solstone journal install-models",),
    "core.check.json:rfdetr.detail": ("solstone journal install-models",),
    "core.doctor.verbose:stdout": (
        "rollup=no_senders",
        "certificate cid",
        "parakeet-cpp",
        "Speakers-analyze",
        "VAD",
        "transcribe",
        "reason_code",
    ),
    "core.doctor.json:capture_health.detail": ("rollup=no_senders",),
    "core.doctor.json:client_binding.detail": ("certificate cid",),
    "core.doctor.json:default_stt_ready.detail": ("parakeet-cpp",),
    "core.doctor.json:default_stt_ready.fix": ("parakeet-cpp",),
    "core.doctor.json:parakeet_cpp_stt_ready.detail": ("parakeet-cpp",),
    "core.doctor.json:speakers_analyze_installation.detail": ("Speakers-analyze",),
    "core.doctor.json:vad_runtime_ready.detail": ("VAD",),
    "core.doctor.json:unretryable_transcribe_input.detail": ("transcribe", "reason_code"),
}


def host_os_tokens() -> frozenset[str]:
    """Collect the running host's OS distro words dynamically (never hardcoded to one build host)."""
    tokens: set[str] = {platform.system().lower()}
    os_release = Path("/etc/os-release")
    if os_release.is_file():
        for line in os_release.read_text(encoding="utf-8", errors="ignore").splitlines():
            if line.startswith(("ID=", "NAME=", "PRETTY_NAME=", "ID_LIKE=")):
                val = line.split("=", 1)[1].strip().strip('"')
                for m in ASCII_WORD_RE.finditer(val):
                    tok = m.group(0).strip(".,:;!?()[]{}\"'")
                    if tok:
                        tokens.add(tok)
    return frozenset(tokens)


MIN_DOM_ENTRIES = 120
MIN_DOM_SCENARIOS = 40
MIN_CLI_ENTRIES = 45
MIN_CLI_SCENARIOS = 15

REQUIRED_DOM_SCENARIOS = frozenset({
    "init.loading.title",
    "init.loading.status_failed",
    "setup.welcome",
    "setup.signin",
    "setup.folder",
    "setup.folder.error_empty",
    "setup.folder.error_overlap",
    "setup.running",
    "setup.failed",
    "setup.mark.proposed",
    "setup.mark.with_icon_names",
    "setup.mark.unavailable",
    "setup.mark.locked_name",
    "setup.mark.name_error",
    "setup.thinking.choices",
    "setup.thinking.downloads_progress",
    "setup.thinking.downloads_error",
    "home.running",
    "home.stopped",
    "home.models_missing",
    "home.authoritative_false",
    "home.handoff_continue",
    "home.other_account",
    "location.normal",
    "location.confirm_new_journal",
    "location.confirm_switch",
    "location.continuation_locked",
    "location.continuation_unreadable",
    "location.busy",
    "location.handoff_error",
    "location.folder_open_error",
    "location.pin_reset",
    "run.running",
    "run.stopped",
    "run.starting",
    "devices.not_running",
    "devices.loading",
    "devices.load_error",
    "devices.empty",
    "devices.list_with_peer",
    "devices.observer_handle_only",
    "devices.network_closed",
    "devices.network_open_direct",
    "devices.network_open_agents",
    "devices.network_open_until",
    "devices.network_bind_failed",
    "devices.network_load_failed",
    "devices.remove_confirm",
    "pairing.opening",
    "pairing.open_device",
    "pairing.open_this_pc",
    "pairing.expired",
    "pairing.network_closed",
    "pairing.failed_with_reason",
    "pairing.paired_named",
    "pairing.paired_unnamed",
    "pairing.paired_removed",
    "pairing.paired_remove_failed",
    "backup.pane",
    "startup.pane",
    "updates.unavailable",
    "updates.idle",
    "updates.up_to_date",
    "updates.checking",
    "updates.available",
    "updates.deferral_metered",
    "updates.downloading",
    "updates.ready",
    "updates.installing",
    "updates.failed_check",
    "updates.failed_download",
    "updates.failed_install",
    "updates.failed_stop",
    "updates.action_error",
    "updates.prefs_error",
})

REQUIRED_CLI_SCENARIOS = frozenset({
    "journal.help",
    "journal.unknown_command",
    "journal.status.absent",
    "journal.status.present_uncommitted",
    "journal.status.unreadable_identity",
    "journal.path",
    "journal.root",
    "journal.about.offline",
    "journal.setup.help",
    "journal.setup.bad_flag",
    "journal.lock.reset.help",
    "journal.notify.help",
    "journal.up.help",
    "journal.down.help",
    "core.help",
    "core.check.text",
    "core.check.json",
    "core.doctor.help",
    "core.doctor.bad_flag",
    "core.doctor.verbose",
    "core.doctor.json",
})

BRACKET_RE = re.compile(r"⟦[^⟦⟧]*⟧")
ASCII_WORD_RE = re.compile(r"[A-Za-z][A-Za-z0-9._:/-]*")
PHRASE_RES = tuple(
    re.compile(r"(?<![A-Za-z])" + re.escape(p) + r"(?![A-Za-z])")
    for p in ALLOWED_PHRASES
)


def transform_text_segment(segment: str) -> str:
    """Wrap literal text in ⟦...⟧ with vowel expansion, preserving fixed marks."""
    if not re.search(r"[A-Za-z]", segment):
        return segment
    leading_len = len(segment) - len(segment.lstrip(" \t\r\n"))
    trailing_len = len(segment) - len(segment.rstrip(" \t\r\n"))
    leading = segment[:leading_len]
    trailing = segment[len(segment) - trailing_len:] if trailing_len else ""
    core = segment[leading_len:len(segment) - trailing_len if trailing_len else len(segment)]

    parts: list[str] = []
    pos = 0
    for match in PROTECTED_INLINE_RE.finditer(core):
        if match.start() > pos:
            parts.append(core[pos:match.start()].translate(VOWEL_MAP))
        parts.append(match.group(0))
        pos = match.end()
    if pos < len(core):
        parts.append(core[pos:].translate(VOWEL_MAP))
    return f"{leading}⟦{''.join(parts)}⟧{trailing}"


def _find_matching_brace(text: str, start: int) -> int:
    """Given text[start] == '{', return index of its matching '}', or -1."""
    depth = 0
    in_str = False
    i = start
    while i < len(text):
        ch = text[i]
        if in_str:
            if ch == "\\" and i + 1 < len(text):
                i += 2
                continue
            if ch == '"':
                in_str = False
        else:
            if ch == '"':
                in_str = True
            elif ch == "{":
                depth += 1
            elif ch == "}":
                depth -= 1
                if depth == 0:
                    return i
        i += 1
    return -1


def transform_fluent_pattern(pattern: str) -> str:
    """Transform a Fluent pattern string while preserving placeholders,
    string literals, and selector headers/keys verbatim."""
    out: list[str] = []
    pos = 0
    n = len(pattern)
    while pos < n:
        brace = pattern.find("{", pos)
        if brace == -1:
            out.append(transform_text_segment(pattern[pos:]))
            break
        if brace > pos:
            out.append(transform_text_segment(pattern[pos:brace]))
        end = _find_matching_brace(pattern, brace)
        if end == -1:
            raise ValueError(f"unmatched '{{' in Fluent pattern: {pattern!r}")
        expr = pattern[brace:end + 1]
        if "->" in expr:
            out.append(transform_fluent_select(expr))
        else:
            out.append(expr)
        pos = end + 1
    result = "".join(out)
    if check_unbalanced_brackets(result):
        raise ValueError(f"unbalanced brackets produced: {pattern!r} -> {result!r}")
    return result


def transform_fluent_select(expr: str) -> str:
    """Transform branch bodies inside a Fluent select expression `{ $x -> ... }`."""
    arrow = expr.find("->")
    header = expr[:arrow + 2]
    body = expr[arrow + 2:-1]
    out: list[str] = [header]
    i = 0
    n = len(body)
    while i < n:
        # Copy whitespace and comments before next branch header.
        ws_start = i
        while i < n and body[i] in " \t\r\n":
            i += 1
        out.append(body[ws_start:i])
        if i >= n:
            break
        # Branch marker: optional '*', then '[key]'.
        marker_start = i
        if body[i] == "*":
            i += 1
        if i >= n or body[i] != "[":
            raise ValueError(f"expected '[' in Fluent select branch: {expr!r}")
        close = body.find("]", i)
        if close == -1:
            raise ValueError(f"unclosed '[' in Fluent select branch: {expr!r}")
        i = close + 1
        if i < n and body[i] == " ":
            i += 1
        out.append(body[marker_start:i])
        # Collect branch pattern until next branch line (`^\s*\*?\[`) or end.
        pat_start = i
        depth = 0
        in_str = False
        while i < n:
            ch = body[i]
            if in_str:
                if ch == "\\" and i + 1 < n:
                    i += 2
                    continue
                if ch == '"':
                    in_str = False
                i += 1
                continue
            if ch == '"':
                in_str = True
                i += 1
                continue
            if ch == "{":
                depth += 1
                i += 1
                continue
            if ch == "}":
                depth -= 1
                i += 1
                continue
            if ch == "\n" and depth == 0:
                j = i + 1
                while j < n and body[j] in " \t":
                    j += 1
                if j < n and (body[j] == "[" or (body[j] == "*" and j + 1 < n and body[j + 1] == "[")):
                    break
            i += 1
        branch_pat = body[pat_start:i]
        out.append(transform_fluent_pattern(branch_pat))
    out.append("}")
    return "".join(out)


def parse_ftl_messages(text: str) -> dict[str, str]:
    """Parse top-level Fluent messages into {id: raw_pattern_text}."""
    messages: dict[str, str] = {}
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        if not line or line.startswith("#") or line[0].isspace():
            i += 1
            continue
        if "=" not in line:
            i += 1
            continue
        key, first_val = line.split("=", 1)
        key = key.strip()
        if not re.fullmatch(r"[A-Za-z][A-Za-z0-9._-]*", key):
            i += 1
            continue
        buf = [first_val[1:] if first_val.startswith(" ") else first_val]
        i += 1
        while i < len(lines):
            nxt = lines[i]
            if nxt and not nxt[0].isspace() and not nxt.startswith("#") and "=" in nxt:
                break
            if nxt.startswith("#"):
                break
            buf.append(nxt)
            i += 1
        while buf and buf[-1] == "":
            buf.pop()
        messages[key] = "\n".join(buf)
    return messages


def transform_ftl_document(text: str) -> tuple[str, int]:
    """Transform every message in a Fluent document, preserving key names."""
    messages = parse_ftl_messages(text)
    chunks: list[str] = []
    for key, val in messages.items():
        if val.startswith("\n"):
            # Multiline block pattern: keep leading newline before transformed body.
            transformed = "\n" + transform_fluent_pattern(val[1:])
        else:
            transformed = transform_fluent_pattern(val)
        chunks.append(f"{key} = {transformed}")
    return "\n\n".join(chunks) + "\n", len(messages)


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


def strip_bracketed(text: str) -> str:
    """Replace each ⟦...⟧ span with a SPACE so adjacent tokens never fuse."""
    stripped = text
    while BRACKET_RE.search(stripped):
        stripped = BRACKET_RE.sub(" ", stripped)
    return stripped


def find_unbracketed_hits(text: str, scope: str = "ui", extra_allowed: frozenset[str] = frozenset()) -> list[str]:
    stripped = strip_bracketed(text)
    # Remove URLs, emails, and synthetic filesystem paths BEFORE brand phrase
    # stripping so `https://solstone.me/...` does not leave a bare `https://`.
    stripped = re.sub(r"https?://[^\s,);>\"']+", " ", stripped)
    stripped = re.sub(r"[^\s@<>]+@solstone\.app", " ", stripped)
    stripped = re.sub(r"/tmp/solstone-pseudo-[^\s,;)\"']*", " ", stripped)
    stripped = re.sub(r"C:\\\\Users\\\\FxOwner[^\s,;)\"']*", " ", stripped)
    stripped = re.sub(r"C:\\Users\\FxOwner[^\s,;)\"']*", " ", stripped)
    stripped = re.sub(r"/Users/FxOwner[^\s,;)\"']*", " ", stripped)
    stripped = re.sub(r"~/[^\s,;)\"']*", " ", stripped)
    for rx in PHRASE_RES:
        stripped = rx.sub(" ", stripped)
    scoped = SCOPED_ALLOWED_TOKENS.get(scope, frozenset())

    hits: list[str] = []
    for match in ASCII_WORD_RE.finditer(stripped):
        token = match.group(0).strip(".,:;!?()[]{}\"'`<>|=+*&^%$#@~\\")
        if not token:
            continue
        if token in ALLOWED_TOKENS or token in scoped or token in extra_allowed:
            continue
        if re.fullmatch(r"v?\d+(?:\.\d+)+(?:-[A-Za-z0-9.]+)?", token):
            continue
        if re.fullmatch(r"\d+[smhd]?", token):
            continue
        hits.append(token)
    return hits


def check_plural_branch_divergence(messages: dict[str, str], catalog_name: str) -> list[str]:
    """Detect simple `[one]` vs `[other]` plural messages whose templates are identical."""
    failures: list[str] = []
    for msg_id, raw in sorted(messages.items()):
        if "->" not in raw or "[one]" not in raw or "[other]" not in raw:
            continue
        # Only flag top-level single-selector cardinal messages where both branches are plain lines.
        if raw.count("->") != 1:
            continue
        one_match = re.search(r"\[one\]\s*([^\n]+)", raw)
        other_match = re.search(r"\*\[other\]\s*([^\n]+)", raw)
        if not one_match or not other_match:
            continue
        one_tpl = re.sub(r"\s+", " ", one_match.group(1)).strip()
        other_tpl = re.sub(r"\s+", " ", other_match.group(1)).strip()
        # Normalize `{ $var }` vs literal `1` only when comparing exact equality.
        if one_tpl == other_tpl:
            key = f"{catalog_name}:{msg_id}"
            if key in PLURAL_DIVERGENCE_EXEMPTIONS:
                continue
            failures.append(f"{key}: [one] and [other] are identical: {one_tpl!r}")
    return failures


def check_protected_slots_and_risk(root: Path, catalog: str, messages: dict[str, str]) -> tuple[list[str], list[str], dict[str, int]]:
    """Verify protected_slots survive en-XA wrapping and non-routine risk entries match source-lock."""
    meta_dir = root / "i18n" / catalog / "meta"
    lock_path = root / "i18n" / catalog / "source-lock.json"
    lock_data = json.loads(lock_path.read_text(encoding="utf-8"))
    lock_map = {entry["id"]: entry["source"] for entry in lock_data.get("messages", [])}

    slot_failures: list[str] = []
    risk_failures: list[str] = []
    risk_counts: dict[str, int] = {"routine": 0, "consent": 0, "legal": 0, "other": 0}

    for meta_path in sorted(meta_dir.glob("*.json")):
        meta = json.loads(meta_path.read_text(encoding="utf-8"))
        msg_id = meta_path.stem
        risk = meta.get("risk", "routine")
        if risk in risk_counts:
            risk_counts[risk] += 1
        else:
            risk_counts["other"] += 1

        if risk in ("legal", "consent"):
            meta_rev = meta.get("source_revision")
            lock_rev = lock_map.get(msg_id)
            if not meta_rev or meta_rev != lock_rev:
                risk_failures.append(
                    f"{catalog}:{msg_id}: risk={risk} source_revision mismatch (meta={meta_rev!r}, lock={lock_rev!r})"
                )

        slots = [s for s in meta.get("protected_slots", []) if s.get("kind") != "whitespace"]
        if not slots:
            continue
        source = messages.get(msg_id)
        if source is None:
            slot_failures.append(f"{catalog}:{msg_id}: missing from en-US.ftl")
            continue
        xa = transform_fluent_pattern(source)
        for slot in slots:
            name = slot.get("name", "")
            val = slot.get("value", "")
            token = f"{{ ${name} }}" if name else ""
            if token and token in source:
                if source.count(token) != xa.count(token):
                    slot_failures.append(
                        f"{catalog}:{msg_id}: protected slot placeholder {token} altered in {xa!r}"
                    )
            elif val and val in source and val not in xa:
                slot_failures.append(
                    f"{catalog}:{msg_id}: protected slot {name}={val!r} mutated in {xa!r}"
                )
    return slot_failures, risk_failures, risk_counts


def snapshot_committed_hashes(root: Path) -> dict[str, str]:
    hashes: dict[str, str] = {}
    for sub in (
        "i18n/cli",
        "i18n/windows-app",
        "i18n/push",
        "i18n/generated/cli",
        "i18n/generated/windows-app",
        "i18n/generated/push",
    ):
        base = root / sub
        if not base.is_dir():
            continue
        for path in sorted(p for p in base.rglob("*") if p.is_file()):
            hashes[str(path.relative_to(root))] = hashlib.sha256(path.read_bytes()).hexdigest()
    return hashes


def transform_setup_copy_obj(obj):
    if isinstance(obj, dict):
        return {
            k: v if k in {"schema", "id"} else transform_setup_copy_obj(v)
            for k, v in obj.items()
        }
    if isinstance(obj, list):
        return [transform_setup_copy_obj(item) for item in obj]
    if isinstance(obj, str):
        parts: list[str] = []
        pos = 0
        for match in re.finditer(r"\{[A-Za-z_][A-Za-z0-9_]*\}", obj):
            if match.start() > pos:
                parts.append(transform_text_segment(obj[pos:match.start()]))
            parts.append(match.group(0))
            pos = match.end()
        if pos < len(obj):
            parts.append(transform_text_segment(obj[pos:]))
        return "".join(parts)
    return obj


def build_synthetic_setup_copy(out_path: Path) -> Path:
    """Create a synthetic en-XA setup-copy.json payload matching solstone.setup-copy.v1."""
    raw = {
        "schema": "solstone.setup-copy.v1",
        "heading": "set up your journal",
        "welcome": {
            "title": "welcome to solstone",
            "body": "your journal stays on this computer.",
            "how_it_fits": [
                "welcome to solstone",
                "your journal stays on this computer.",
                "solstone.me connects your own devices.",
            ],
        },
        "fits": {
            "title": "what this sets up",
            "journal_term": "your journal",
            "journal": "stays on this computer.",
            "app_term": "the solstone app",
            "app": "runs on this computer.",
            "thinking_term": "thinking",
            "thinking": "makes sense of what you record.",
        },
        "login": {
            "label": "start automatically when you sign in",
            "help": "keeps your journal running.",
        },
        "folder": {
            "title": "where your journal lives",
            "help": "everything your journal keeps stays here.",
            "change": "choose another folder",
            "continue": "continue",
        },
        "mark": {
            "title": "your journal's mark",
            "help": "this mark identifies your journal.",
            "error": "couldn't load a mark right now.",
            "permanence": "this mark stays with this journal.",
            "try_another": "try another mark",
            "continue": "continue",
        },
        "name": {
            "label": "your name",
            "placeholder": "first name, or what you go by",
            "help": "your journal uses this in summaries.",
            "error_required": "enter the name you want your journal to use.",
            "error_path": "enter a name, not a file path.",
            "error_invalid": "enter your name as plain text.",
            "error_placeholder": "enter a name you go by.",
        },
        "thinking": {
            "title": "thinking",
            "choices": [
                {"id": "local", "label": "on this computer", "description": "stays on this computer."},
                {"id": "spp", "label": "private hosted thinking", "description": "runs privately."},
                {"id": "byo", "label": "your own key", "description": "bring your own provider."},
                {"id": "later", "label": "decide later", "description": "finish setup first."},
            ],
            "default_line": "recommended download is {size}.",
            "size_unknown": "download size unavailable.",
            "choose_later": "choose later",
            "change": "change",
            "later": "later",
            "continue": "continue",
            "check_unknown": "could not check this computer.",
            "spare_computer_summary": "use another computer",
            "spare_computer_body": "you can connect another computer later.",
        },
        "downloads": {
            "speech": "speech model",
            "thinking": "thinking model",
            "progress": "downloading",
            "cancel": "cancel",
            "retry": "retry",
            "error": "download failed",
            "idle": "waiting",
            "complete": "done",
            "cancelled": "cancelled",
        },
        "footer": "your journal stays on this computer.",
    }
    transformed = transform_setup_copy_obj(raw)
    out_path.write_text(json.dumps(transformed, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return out_path


def stage_windows_pseudo_bundle(root: Path, stage_dir: Path) -> tuple[Path, int]:
    """Replace only the embedded en-US FTL string inside a temp copy of api.js."""
    src_js = root / "i18n/generated/windows-app/classic/journal-windows-app/api.js"
    js_text = src_js.read_text(encoding="utf-8")
    match = re.search(r'"en-US": ("(?:\\.|[^"\\])*"),\n', js_text)
    if not match:
        raise RuntimeError("could not locate embedded en-US FTL bundle in classic api.js")
    en_ftl = json.loads(match.group(1))
    xa_ftl, count = transform_ftl_document(en_ftl)
    xa_literal = json.dumps(xa_ftl, ensure_ascii=True)
    out_js = js_text[:match.start(1)] + xa_literal + js_text[match.end(1):]
    out_path = stage_dir / "windows-api-en-XA.js"
    out_path.write_text(out_js, encoding="utf-8")
    return out_path, count


def stage_cli_pseudo_bundle(root: Path, stage_dir: Path) -> tuple[Path, int]:
    """Stage a copy of i18n/generated/cli/rust/journal-cli with en-US transformed to en-XA."""
    src_dir = root / "i18n/generated/cli/rust/journal-cli"
    out_dir = stage_dir / "cli-rust"
    shutil.copytree(src_dir, out_dir)

    en_ftl_path = out_dir / "en-US.ftl"
    en_deflate_path = out_dir / "en-US.ftl.deflate"
    en_ftl = en_ftl_path.read_text(encoding="utf-8")
    xa_ftl, raw_count = transform_ftl_document(en_ftl)
    en_ftl_path.write_text(xa_ftl, encoding="utf-8")

    compact_ftl = zlib.decompress(en_deflate_path.read_bytes(), -15).decode("utf-8")
    xa_compact, compact_count = transform_ftl_document(compact_ftl)
    if raw_count != compact_count:
        raise RuntimeError(f"CLI FTL count mismatch: raw={raw_count} compact={compact_count}")
    comp = zlib.compressobj(9, zlib.DEFLATED, -15)
    en_deflate_path.write_bytes(comp.compress(xa_compact.encode("utf-8")) + comp.flush())
    return out_dir, compact_count


def run_cli_probes(root: Path, cli_bundle_dir: Path, stage_dir: Path) -> tuple[list[dict], set[str], list[dict]]:
    """Build solstone-core and solstone-core-journal with the staged en-XA CLI bundle and run probes."""
    rust_target = os.environ.get("RUST_TARGET_DIR", str(root / "core/target"))
    pseudo_target = str(Path(rust_target) / "pseudo-locale-cli-win")
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = pseudo_target
    env["SOLSTONE_PSEUDO_CLI_CATALOG_DIR"] = str(cli_bundle_dir)
    env["LANG"] = "en_US.UTF-8"
    env["LC_ALL"] = "en_US.UTF-8"
    env.pop("SOLSTONE_LANG", None)
    env.pop("SOL_SUPERVISOR_SPAWNED", None)

    build_cmd = [
        "cargo", "build",
        "--manifest-path", str(root / "core/Cargo.toml"),
        "-p", "solstone-core",
        "-p", "solstone-core-journal-bin",
        "--bins", "--locked", "--offline",
    ]
    subprocess.run(build_cmd, cwd=root, env=env, check=True)

    debug_dir = Path(pseudo_target) / "debug"
    journal_bin = debug_dir / "solstone-core-journal"
    core_bin = debug_dir / "solstone-core"
    if not journal_bin.is_file() or not core_bin.is_file():
        raise RuntimeError(f"expected built binaries under {debug_dir}")

    home_dir = stage_dir / "home"
    home_dir.mkdir(parents=True, exist_ok=True)
    absent_journal = stage_dir / "journal-absent"
    empty_journal = stage_dir / "journal-empty"
    empty_journal.mkdir(parents=True, exist_ok=True)
    bad_id_journal = stage_dir / "journal-bad-id"
    (bad_id_journal / "link").mkdir(parents=True, exist_ok=True)
    (bad_id_journal / "link/state.json").write_text("{corrupt", encoding="utf-8")
    sock_path = stage_dir / "private.sock"

    def probe_env(journal_path: Path) -> dict[str, str]:
        p = os.environ.copy()
        p["HOME"] = str(home_dir)
        p["SOLSTONE_JOURNAL"] = str(journal_path)
        p["SOLSTONE_JOURNAL_SOCKET"] = str(sock_path)
        p["LANG"] = "en_US.UTF-8"
        p["LC_ALL"] = "en_US.UTF-8"
        p.pop("SOLSTONE_LANG", None)
        p.pop("SOL_SUPERVISOR_SPAWNED", None)
        return p

    probes = [
        ("journal.help", "cli_help", [str(journal_bin), "--help"], absent_journal, False),
        ("journal.unknown_command", "cli_help", [str(journal_bin), "fx-unknown-cmd"], absent_journal, False),
        ("journal.status.absent", "cli_status", [str(journal_bin), "status"], absent_journal, False),
        ("journal.status.present_uncommitted", "cli_status", [str(journal_bin), "status"], empty_journal, False),
        ("journal.status.unreadable_identity", "cli_status", [str(journal_bin), "status"], bad_id_journal, False),
        ("journal.path", "cli_status", [str(journal_bin), "path"], empty_journal, False),
        ("journal.root", "cli_status", [str(journal_bin), "root"], empty_journal, False),
        ("journal.about.offline", "ui", [str(journal_bin), "about"], empty_journal, False),
        ("journal.setup.help", "cli_help", [str(journal_bin), "setup", "--help"], empty_journal, False),
        ("journal.setup.bad_flag", "cli_help", [str(journal_bin), "setup", "--fx-bad-flag"], empty_journal, False),
        ("journal.lock.reset.help", "cli_help", [str(journal_bin), "lock", "reset", "--help"], empty_journal, False),
        ("journal.notify.help", "cli_help", [str(journal_bin), "notify", "--help"], empty_journal, False),
        ("journal.up.help", "cli_help", [str(journal_bin), "up", "--help"], empty_journal, False),
        ("journal.down.help", "cli_help", [str(journal_bin), "down", "--help"], empty_journal, False),
        ("core.help", "cli_help", [str(core_bin), "--help"], empty_journal, False),
        ("core.check.text", "ui", [str(core_bin), "check"], empty_journal, False),
        ("core.check.json", "cli_json", [str(core_bin), "check", "--json"], empty_journal, True),
        ("core.doctor.help", "cli_help", [str(core_bin), "doctor", "--help"], empty_journal, False),
        ("core.doctor.bad_flag", "cli_help", [str(core_bin), "doctor", "--fx-bad-flag"], empty_journal, False),
        ("core.doctor.verbose", "cli_doctor", [str(core_bin), "doctor", "--verbose"], empty_journal, False),
        ("core.doctor.json", "cli_json", [str(core_bin), "doctor", "--json"], empty_journal, True),
    ]

    entries: list[dict] = []
    scenarios: set[str] = set()
    violations: list[dict] = []
    host_name = socket.gethostname()
    os_tokens = host_os_tokens()
    payload_root = str(root / "core/payload")

    for scenario, scope, cmd, journal_path, parse_json in probes:
        proc = subprocess.run(
            cmd,
            cwd=stage_dir,
            env=probe_env(journal_path),
            capture_output=True,
            text=True,
            timeout=60,
            check=False,
        )
        scenarios.add(scenario)
        if proc.returncode < 0 or proc.returncode == 101 or "panicked at " in proc.stderr:
            violations.append({
                "id": f"{scenario}:crash",
                "scope": scope,
                "unbalanced": False,
                "hits": [f"exit={proc.returncode}"],
                "text": (proc.stderr or proc.stdout)[:400],
            })
            continue
        if not proc.stdout.strip() and not proc.stderr.strip():
            violations.append({
                "id": f"{scenario}:empty",
                "scope": scope,
                "unbalanced": False,
                "hits": ["empty-output"],
                "text": "",
            })
            continue
        temp_paths = (
            str(absent_journal),
            str(empty_journal),
            str(bad_id_journal),
            str(sock_path),
            str(home_dir),
            str(stage_dir),
            payload_root,
            debug_dir.as_posix(),
        )
        if parse_json:
            payload = proc.stdout.strip()
            if payload:
                data = json.loads(payload)
                texts = _extract_owner_json_strings(data, scenario)
                for field_id, value in texts:
                    entries.append({"id": field_id, "scope": scope, "text": value})
            if proc.stderr.strip():
                entries.append({"id": f"{scenario}:stderr", "scope": scope, "text": proc.stderr.strip()})
        else:
            combined_out = proc.stdout.strip()
            combined_err = proc.stderr.strip()
            if combined_out:
                entries.append({"id": f"{scenario}:stdout", "scope": scope, "text": combined_out})
            if combined_err:
                entries.append({"id": f"{scenario}:stderr", "scope": scope, "text": combined_err})

        for entry in entries:
            if entry["id"].startswith(scenario) and "checked" not in entry:
                entry["checked"] = True
                if entry["id"] in EXTERNAL_SOURCE_FIELDS:
                    continue
                cleaned = entry["text"]
                cleaned = re.sub(r"/(?:home|var|tmp)/[^\s,;)\"'⟦⟧]*", " ", cleaned)
                for p in temp_paths:
                    cleaned = cleaned.replace(p, " ")
                if scenario == "core.check.text":
                    # `ced.detail` in `core.check.text` comes from EXTERNAL_SOURCE_FIELDS.
                    cleaned = cleaned.replace("solstone journal check", " ")
                    cleaned = cleaned.replace("INSTALL.md", " ")
                    cleaned = cleaned.replace(
                        "unsupported-location",
                        " ",
                    ).replace(
                        "this copy of the journal isn't running from an installed package, so its files can't be checked.",
                        " ",
                    )
                if scenario == "core.doctor.verbose":
                    # `search_index` and `brain` rows read from i18n/catalog/ (EXTERNAL_SOURCE_FIELDS).
                    cleaned = cleaned.replace("search is up to date with your journal.", " ")
                    cleaned = cleaned.replace("not checked yet", " ")
                    cleaned = cleaned.replace("solstone journal install-provider parakeet", " ")
                    cleaned = cleaned.replace("solstone journal doctor", " ")
                if scenario == "core.doctor.json":
                    cleaned = cleaned.replace("solstone journal install-provider parakeet", " ")
                    cleaned = cleaned.replace("solstone journal doctor", " ")
                for tech_phrase in DOCTOR_ENTRY_TECHNICAL_PHRASES.get(entry["id"], ()):
                    cleaned = re.sub(
                        r"(?<![A-Za-z0-9_])" + re.escape(tech_phrase) + r"(?![A-Za-z0-9_])",
                        " ",
                        cleaned,
                    )
                extra = frozenset({host_name})
                if scope == "cli_help":
                    extra = extra | CLI_HELP_EXTRA_TOKENS
                elif scope in ("cli_doctor", "cli_json"):
                    if entry["id"] in (
                        "core.doctor.verbose:stdout",
                        "core.doctor.json:default_stt_ready.detail",
                        "core.doctor.json:speakers_analyze_installation.detail",
                        "core.doctor.json:unretryable_transcribe_input.detail",
                    ):
                        extra = extra | frozenset({"helper", "helper-not-executable", "corrupt_input"})
                elif scenario in ("core.check.text", "journal.about.offline"):
                    extra = extra | os_tokens | frozenset({"journal", host_name})
                unbalanced = check_unbalanced_brackets(entry["text"])
                hits = find_unbracketed_hits(cleaned, scope=scope, extra_allowed=extra)
                if unbalanced or hits:
                    violations.append({
                        "id": entry["id"],
                        "scope": scope,
                        "unbalanced": unbalanced,
                        "hits": hits,
                        "text": entry["text"][:400],
                    })
    return entries, scenarios, violations


def _extract_owner_json_strings(data, prefix: str) -> list[tuple[str, str]]:
    out: list[tuple[str, str]] = []
    if isinstance(data, dict):
        if "checks" in data and isinstance(data["checks"], list):
            for idx, chk in enumerate(data["checks"]):
                if not isinstance(chk, dict):
                    continue
                name = chk.get("name", str(idx))
                for field in ("detail", "fix"):
                    val = chk.get(field)
                    if isinstance(val, str) and val.strip():
                        out.append((f"{prefix}:{name}.{field}", val))
                ex = chk.get("execution_error")
                if isinstance(ex, dict) and isinstance(ex.get("message"), str) and ex["message"].strip():
                    out.append((f"{prefix}:{name}.execution_error.message", ex["message"]))
    return out


def self_test() -> int:
    # 1. Pre-interpolation wrapping & vowel expansion.
    sample = transform_fluent_pattern("no answer: { $reason }")
    assert sample == "⟦nöö åånswéér:⟧ { $reason }", f"unexpected: {sample!r}"
    assert find_unbracketed_hits(sample.replace("{ $reason }", "execution")) == ["execution"]
    assert find_unbracketed_hits(sample.replace("{ $reason }", "⟦rééååsöön⟧")) == []

    # 2. Space-emitting strip_bracketed prevents token fusion.
    fused = "⟦åå⟧WORD⟦bb⟧"
    assert strip_bracketed(fused) == " WORD ", f"fusion bug: {strip_bracketed(fused)!r}"
    assert find_unbracketed_hits(fused) == ["WORD"], f"fused token missed: {fused!r}"

    # 3. Protected inline marks remain verbatim inside brackets.
    brand = transform_fluent_pattern("the solstone app by sol pbc at https://solstone.me")
    assert "solstone" in brand and "sol pbc" in brand and "https://solstone.me" in brand, brand
    assert brand.startswith("⟦") and brand.endswith("⟧"), brand

    # 4. Select expressions transform branch bodies without mutating keys.
    sel = transform_fluent_pattern(
        "{ $quantity ->\n    [one] { $quantity } byte\n   *[other] { $quantity } bytes\n}"
    )
    assert "[one] { $quantity } ⟦bytéé⟧" in sel, sel
    assert "*[other] { $quantity } ⟦bytéés⟧" in sel, sel
    assert not check_unbalanced_brackets(sel), sel

    # 5. Zero common English UI words or unknown wire tokens in global allowlist.
    for word in (
        "status", "unavailable", "running", "journal", "home", "local", "enter",
        "name", "devices", "loading", "bytes", "unknown", "failed", "error",
        "cancel", "close", "switch", "backup", "startup", "updates",
        "wire_unknown_net", "wire_observer_1", "observer_handle",
    ):
        assert find_unbracketed_hits(word) == [word], f"word leaked into allowlist: {word}"

    # 6. Catalog-wide transformation check across all 3 catalogs (no disk mutation).
    counts = {}
    for cat in ("cli", "windows-app", "push"):
        src = ROOT / "i18n" / cat / "source/en-US.ftl"
        msgs = parse_ftl_messages(src.read_text(encoding="utf-8"))
        assert len(msgs) >= MIN_CATALOG_COUNTS[cat], f"{cat}: {len(msgs)} < {MIN_CATALOG_COUNTS[cat]}"
        for mid, pat in msgs.items():
            xa = transform_fluent_pattern(pat)
            assert not check_unbalanced_brackets(xa), f"{cat}:{mid} unbalanced: {xa!r}"
        slot_fail, risk_fail, _ = check_protected_slots_and_risk(ROOT, cat, msgs)
        assert not slot_fail, f"{cat} protected_slots failures: {slot_fail[:10]}"
        assert not risk_fail, f"{cat} risk integrity failures: {risk_fail[:10]}"
        counts[cat] = len(msgs)

    # Confirm plural divergence canary detects an identical [one]/[other] fixture.
    bad_plural = check_plural_branch_divergence(
        {"fx.size": "{ $quantity ->\n    [one] { $quantity } bytes\n   *[other] { $quantity } bytes\n}"},
        "fx",
    )
    assert len(bad_plural) == 1, f"plural canary failed to catch identical branches: {bad_plural}"

    print(
        f"pseudo-locale-cli-win self-test ok: "
        f"cli={counts['cli']} windows-app={counts['windows-app']} push={counts['push']} "
        f"protected_slots=ok risk_lock=ok"
    )
    return 0


def run_check(args: argparse.Namespace) -> int:
    hashes_before = snapshot_committed_hashes(ROOT)
    stage_dir = Path(tempfile.mkdtemp(prefix="solstone-pseudo-"))
    catalog_counts: dict[str, int] = {}
    plural_failures: list[str] = []
    slot_failures: list[str] = []
    risk_failures: list[str] = []
    risk_summary: dict[str, dict[str, int]] = {}
    dom_violations: list[dict] = []
    cli_violations: list[dict] = []
    dom_entries: list[dict] = []
    dom_scenarios: set[str] = set()
    dom_canaries: dict[str, bool] = {}
    cli_entries: list[dict] = []
    cli_scenarios: set[str] = set()

    try:
        # (a) Catalog-wide transform, protected slots, plural divergence, risk integrity.
        for cat in ("cli", "windows-app", "push"):
            src = ROOT / "i18n" / cat / "source/en-US.ftl"
            msgs = parse_ftl_messages(src.read_text(encoding="utf-8"))
            catalog_counts[cat] = len(msgs)
            if len(msgs) < MIN_CATALOG_COUNTS[cat]:
                print(f"error: {cat} entry count {len(msgs)} < {MIN_CATALOG_COUNTS[cat]}", file=sys.stderr)
                return 1
            for mid, pat in msgs.items():
                xa = transform_fluent_pattern(pat)
                if check_unbalanced_brackets(xa):
                    slot_failures.append(f"{cat}:{mid}: unbalanced brackets in {xa!r}")
            plural_failures.extend(check_plural_branch_divergence(msgs, cat))
            s_fail, r_fail, r_counts = check_protected_slots_and_risk(ROOT, cat, msgs)
            slot_failures.extend(s_fail)
            risk_failures.extend(r_fail)
            risk_summary[cat] = r_counts

        # (b) Windows Journal DOM sweep via Node.
        win_bundle, win_bundle_count = stage_windows_pseudo_bundle(ROOT, stage_dir)
        setup_copy_path = build_synthetic_setup_copy(stage_dir / "setup-copy-en-XA.json")
        dom_report_path = stage_dir / "dom-report.json"
        dom_script = ROOT / "core/crates/solstone-core-journal-app/tests/pseudo_locale_dom.mjs"
        dom_proc = subprocess.run(
            [
                "node", str(dom_script),
                "--bundle", str(win_bundle),
                "--setup-copy", str(setup_copy_path),
                "--report", str(dom_report_path),
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=60,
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
        dom_canaries = dom_report.get("canaries", {})
        for entry in dom_entries:
            scope = entry.get("scope", "ui")
            text = entry.get("text", "")
            unbalanced = check_unbalanced_brackets(text)
            hits = find_unbracketed_hits(text, scope=scope)
            if unbalanced or hits:
                dom_violations.append({
                    "id": entry.get("id", "?"),
                    "scope": scope,
                    "unbalanced": unbalanced,
                    "hits": hits,
                    "text": text[:400],
                })

        # (c) Representative CLI binary probes with throwaway en-XA CLI bundle.
        if not args.skip_cli:
            cli_bundle_dir, cli_bundle_count = stage_cli_pseudo_bundle(ROOT, stage_dir)
            cli_entries, cli_scenarios, cli_violations = run_cli_probes(ROOT, cli_bundle_dir, stage_dir)
        else:
            cli_bundle_count = 0

        hashes_after = snapshot_committed_hashes(ROOT)
        unchanged = hashes_before == hashes_after

        missing_dom = sorted(REQUIRED_DOM_SCENARIOS - dom_scenarios)
        bad_canaries = sorted(k for k in ("windows_bundle", "setup_copy") if not dom_canaries.get(k))
        if not args.skip_cli:
            cli_pseudo_hits = sum(
                1 for e in cli_entries if "⟦" in e.get("text", "") and "⟧" in e.get("text", "")
            )
            if cli_pseudo_hits < 10:
                bad_canaries.append(f"cli_bundle(hits={cli_pseudo_hits}<10)")
        missing_cli = [] if args.skip_cli else sorted(REQUIRED_CLI_SCENARIOS - cli_scenarios)

        print(
            f"pseudo-locale-cli-win: "
            f"catalogs(cli={catalog_counts['cli']},windows-app={catalog_counts['windows-app']},push={catalog_counts['push']}) "
            f"win_bundle={win_bundle_count} cli_bundle={cli_bundle_count} "
            f"dom_entries={len(dom_entries)} dom_scenarios={len(dom_scenarios)} "
            f"cli_entries={len(cli_entries)} cli_scenarios={len(cli_scenarios)} "
            f"plural_failures={len(plural_failures)} slot_failures={len(slot_failures)} "
            f"risk_failures={len(risk_failures)} dom_violations={len(dom_violations)} "
            f"cli_violations={len(cli_violations)} committed_unchanged={unchanged}"
        )

        if not unchanged:
            print("error: pseudo-locale mutated committed catalog or generated files!", file=sys.stderr)
        if bad_canaries:
            print("error: failed canaries: " + ", ".join(bad_canaries), file=sys.stderr)
        if missing_dom:
            print("error: missing DOM scenarios: " + ", ".join(missing_dom), file=sys.stderr)
        if missing_cli:
            print("error: missing CLI scenarios: " + ", ".join(missing_cli), file=sys.stderr)
        if len(dom_entries) < MIN_DOM_ENTRIES:
            print(f"error: too few DOM entries ({len(dom_entries)} < {MIN_DOM_ENTRIES})", file=sys.stderr)
        if len(dom_scenarios) < MIN_DOM_SCENARIOS:
            print(f"error: too few DOM scenarios ({len(dom_scenarios)} < {MIN_DOM_SCENARIOS})", file=sys.stderr)
        if not args.skip_cli and len(cli_entries) < MIN_CLI_ENTRIES:
            print(f"error: too few CLI entries ({len(cli_entries)} < {MIN_CLI_ENTRIES})", file=sys.stderr)
        if not args.skip_cli and len(cli_scenarios) < MIN_CLI_SCENARIOS:
            print(f"error: too few CLI scenarios ({len(cli_scenarios)} < {MIN_CLI_SCENARIOS})", file=sys.stderr)

        for label, items in (
            ("plural_failure", plural_failures),
            ("slot_failure", slot_failures),
            ("risk_failure", risk_failures),
        ):
            for item in items[:50]:
                print(f"  {label}: {item}", file=sys.stderr)

        for label, items in (("DOM", dom_violations), ("CLI", cli_violations)):
            for v in items[:100]:
                flag = "UNBALANCED " if v["unbalanced"] else ""
                print(f"  {label} {flag}UNBRACKETED [{v['scope']}] {v['id']}: {v['hits']} -> {v['text']!r}", file=sys.stderr)
            if len(items) > 100:
                print(f"  ... ({len(items) - 100} more {label} violations)", file=sys.stderr)

        summary = {
            "catalog_counts": catalog_counts,
            "risk_summary": risk_summary,
            "win_bundle_count": win_bundle_count,
            "cli_bundle_count": cli_bundle_count,
            "dom_entries": len(dom_entries),
            "dom_scenarios": sorted(dom_scenarios),
            "cli_entries": len(cli_entries),
            "cli_scenarios": sorted(cli_scenarios),
            "bad_canaries": bad_canaries,
            "missing_dom_scenarios": missing_dom,
            "missing_cli_scenarios": missing_cli,
            "plural_failures": plural_failures,
            "slot_failures": slot_failures,
            "risk_failures": risk_failures,
            "dom_violations": dom_violations,
            "cli_violations": cli_violations,
            "committed_unchanged": unchanged,
        }
        if args.json_out:
            Path(args.json_out).write_text(json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

        hard_fail = (
            not unchanged
            or bool(bad_canaries)
            or bool(missing_dom)
            or bool(missing_cli)
            or len(dom_entries) < MIN_DOM_ENTRIES
            or len(dom_scenarios) < MIN_DOM_SCENARIOS
            or (not args.skip_cli and len(cli_entries) < MIN_CLI_ENTRIES)
            or (not args.skip_cli and len(cli_scenarios) < MIN_CLI_SCENARIOS)
        )
        strict_fail = (
            bool(plural_failures)
            or bool(slot_failures)
            or bool(risk_failures)
            or bool(dom_violations)
            or bool(cli_violations)
        )
        return 1 if (hard_fail or (args.strict and strict_fail)) else 0
    finally:
        if not args.keep_stage:
            shutil.rmtree(stage_dir, ignore_errors=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--strict", action="store_true", help="Fail on any violation, plural tie, slot mismatch, or risk mismatch.")
    parser.add_argument("--skip-cli", action="store_true", help="Run catalog + Windows DOM sweeps without building CLI binaries.")
    parser.add_argument("--json-out", help="Write full JSON summary to path.")
    parser.add_argument("--keep-stage", action="store_true", help="Keep temporary staging directory.")
    parser.add_argument("--self-test", action="store_true", help="Run offline Python self-test without Node or Cargo.")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    return run_check(args)


if __name__ == "__main__":
    raise SystemExit(main())

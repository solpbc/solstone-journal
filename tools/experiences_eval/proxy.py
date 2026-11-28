# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Transparent local HTTP recording proxy for capturing exact LLM requests & responses.

Sits between `solstone-core` (configured with `providers.local.endpoint_url`) and an
OpenAI-compatible `llama-server` upstream. Captures the byte-exact prompt text,
SHA-256 prompt hash, sampling parameters, raw response content, token usage, and wall
latency for every generation call so the Gemini judge grades against exactly what the
model saw without injecting test hooks into production Rust code.
"""

from __future__ import annotations

import http.server
import json
import os
import socketserver
import threading
import time
import urllib.error
import urllib.request
from pathlib import Path
from typing import Any

from .rubric import sha256_text


def _extract_prompt_text(req_json: dict[str, Any]) -> str:
    messages = req_json.get("messages")
    if isinstance(messages, list):
        chunks = []
        for msg in messages:
            if not isinstance(msg, dict):
                continue
            role = str(msg.get("role") or "")
            content = msg.get("content")
            if isinstance(content, str):
                chunks.append(f"[{role}]\n{content}" if len(messages) > 1 else content)
            elif isinstance(content, list):
                parts = [
                    str(p.get("text") or "")
                    for p in content
                    if isinstance(p, dict) and p.get("type") == "text"
                ]
                text = "\n".join(parts)
                chunks.append(f"[{role}]\n{text}" if len(messages) > 1 else text)
        return "\n\n".join(chunks)
    if isinstance(req_json.get("prompt"), str):
        return req_json["prompt"]
    return ""


def _classify_experience_stage(prompt_text: str) -> str:
    if "# Per-Facet Experience Detection" in prompt_text or "Facet Activity Digest" in prompt_text:
        return "stage1a_detect_facet"
    if "# Cross-Facet Experience Arbitration" in prompt_text or "## Candidates" in prompt_text:
        return "stage1b_arbitrate"
    if "# Experience Composition" in prompt_text or "## Episode Packet" in prompt_text:
        return "stage2_compose"
    return "unknown"


class RecordingProxy:
    """Thread-safe local HTTP recording proxy forwarding to an upstream OpenAI endpoint."""

    def __init__(self, upstream_url: str, capture_dir: Path, timeout_s: float = 300.0) -> None:
        self.upstream_url = upstream_url.rstrip("/")
        self.capture_dir = capture_dir
        self.timeout_s = timeout_s
        self._lock = threading.Lock()
        self._seq = 0
        self._tag = "default"
        self.records: list[dict[str, Any]] = []
        self._httpd: socketserver.TCPServer | None = None
        self._thread: threading.Thread | None = None
        self.port: int = 0

    def set_tag(self, tag: str) -> None:
        with self._lock:
            self._tag = tag

    def start(self) -> int:
        os.makedirs(self.capture_dir, mode=0o700, exist_ok=True)
        proxy = self

        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self, format: str, *args: Any) -> None:  # noqa: A002
                return

            def _forward(self, method: str) -> None:
                length = int(self.headers.get("Content-Length") or "0")
                req_body = self.rfile.read(length) if length > 0 else b""
                target = f"{proxy.upstream_url}{self.path}"
                fwd_headers = {}
                for k in ("Content-Type", "Authorization", "Accept"):
                    if k in self.headers:
                        fwd_headers[k] = self.headers[k]
                req = urllib.request.Request(
                    target,
                    data=req_body if method == "POST" else None,
                    headers=fwd_headers,
                    method=method,
                )
                t0 = time.monotonic()
                status = 200
                resp_body = b""
                resp_ctype = "application/json"
                try:
                    with urllib.request.urlopen(req, timeout=proxy.timeout_s) as resp:
                        status = resp.status
                        resp_body = resp.read()
                        resp_ctype = resp.headers.get("Content-Type") or "application/json"
                except urllib.error.HTTPError as exc:
                    status = exc.code
                    resp_body = exc.read()
                    resp_ctype = exc.headers.get("Content-Type") or "application/json"
                except Exception as exc:
                    status = 502
                    resp_body = json.dumps({"error": str(exc)}).encode("utf-8")
                latency_s = time.monotonic() - t0

                if method == "POST" and "/chat/completions" in self.path:
                    proxy._record_call(req_body, resp_body, status, latency_s)

                self.send_response(status)
                self.send_header("Content-Type", resp_ctype)
                self.send_header("Content-Length", str(len(resp_body)))
                self.end_headers()
                self.wfile.write(resp_body)

            def do_GET(self) -> None:  # noqa: N802
                self._forward("GET")

            def do_POST(self) -> None:  # noqa: N802
                self._forward("POST")

        class ThreadedServer(socketserver.ThreadingMixIn, http.server.HTTPServer):
            daemon_threads = True
            allow_reuse_address = True

        self._httpd = ThreadedServer(("127.0.0.1", 0), Handler)
        self.port = int(self._httpd.server_address[1])
        self._thread = threading.Thread(target=self._httpd.serve_forever, daemon=True)
        self._thread.start()
        return self.port

    def _record_call(
        self,
        req_body: bytes,
        resp_body: bytes,
        status: int,
        latency_s: float,
    ) -> None:
        try:
            req_json = json.loads(req_body.decode("utf-8"))
        except Exception:
            req_json = {}
        try:
            resp_json = json.loads(resp_body.decode("utf-8"))
        except Exception:
            resp_json = {}

        prompt_text = _extract_prompt_text(req_json)
        prompt_sha = sha256_text(prompt_text)
        stage = _classify_experience_stage(prompt_text)
        choices = resp_json.get("choices") or []
        resp_text = ""
        finish_reason = ""
        if choices and isinstance(choices[0], dict):
            msg = choices[0].get("message") or {}
            resp_text = str(msg.get("content") or "")
            finish_reason = str(choices[0].get("finish_reason") or "")
        usage = resp_json.get("usage") or {}

        with self._lock:
            self._seq += 1
            seq = self._seq
            tag = self._tag
            cap_path = self.capture_dir / f"{seq:04d}_{tag}_{stage}.json"
            full_record = {
                "seq": seq,
                "tag": tag,
                "stage": stage,
                "status": status,
                "latency_s": round(latency_s, 3),
                "prompt_sha256": prompt_sha,
                "prompt_chars": len(prompt_text),
                "prompt_text": prompt_text,
                "request_model": req_json.get("model"),
                "temperature": req_json.get("temperature"),
                "max_tokens": req_json.get("max_tokens"),
                "finish_reason": finish_reason,
                "usage": usage,
                "response_text": resp_text,
            }
            cap_path.write_text(json.dumps(full_record, indent=2) + "\n", encoding="utf-8")
            os.chmod(cap_path, 0o600)
            self.records.append(
                {
                    "seq": seq,
                    "tag": tag,
                    "stage": stage,
                    "status": status,
                    "latency_s": round(latency_s, 3),
                    "prompt_sha256": prompt_sha,
                    "prompt_chars": len(prompt_text),
                    "prompt_tokens": int(usage.get("prompt_tokens") or 0),
                    "completion_tokens": int(usage.get("completion_tokens") or 0),
                    "finish_reason": finish_reason,
                    "capture_file": cap_path.name,
                }
            )

    def stop(self) -> None:
        if self._httpd is not None:
            self._httpd.shutdown()
            self._httpd.server_close()
            self._httpd = None
        if self._thread is not None:
            self._thread.join(timeout=5.0)
            self._thread = None

# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Stdlib Gemini Developer API judge client for Experiences evaluation.

Pins `gemini-3.8-flash` with dynamic auto thinking (no `thinkingLevel` sent),
`maxOutputTokens=65536`, and `temperature=0.0`. Records requested/returned model,
prompt SHA-256, finish reason, and token usage on every call.
"""

from __future__ import annotations

import json
import os
import time
import urllib.error
import urllib.request
from dataclasses import dataclass
from typing import Any

from .rubric import (
    JUDGE_MAX_OUTPUT_TOKENS,
    JUDGE_TEMPERATURE,
    PINNED_JUDGE_MODEL,
    sha256_text,
)

GEMINI_API_BASE = "https://generativelanguage.googleapis.com/v1beta/models"

# Conservative list-price estimates (USD per 1M tokens) used solely as a runaway spend guard.
EST_INPUT_USD_PER_M = 0.50
EST_OUTPUT_USD_PER_M = 3.00


@dataclass
class JudgeCallResult:
    parsed: dict[str, Any]
    model_requested: str
    model_returned: str
    thinking_mode: str
    prompt_sha256: str
    finish_reason: str
    prompt_tokens: int
    candidates_tokens: int
    thoughts_tokens: int
    total_tokens: int
    est_cost_usd: float
    latency_s: float
    raw_text: str


def _estimate_cost(prompt_tokens: int, output_and_thought_tokens: int) -> float:
    return (
        (prompt_tokens / 1_000_000.0) * EST_INPUT_USD_PER_M
        + (output_and_thought_tokens / 1_000_000.0) * EST_OUTPUT_USD_PER_M
    )


def _strip_additional_properties(schema: Any) -> Any:
    """Gemini responseJsonSchema accepts standard JSON Schema; strip unsupported keys if any."""
    if isinstance(schema, dict):
        return {k: _strip_additional_properties(v) for k, v in schema.items()}
    if isinstance(schema, list):
        return [_strip_additional_properties(v) for v in schema]
    return schema


def _parse_json_strict_or_fenced(text: str) -> dict[str, Any]:
    raw = text.strip()
    if raw.startswith("```"):
        lines = raw.splitlines()
        if len(lines) >= 2 and lines[-1].strip() == "```":
            raw = "\n".join(lines[1:-1]).strip()
    try:
        val = json.loads(raw)
        if isinstance(val, dict):
            return val
    except json.JSONDecodeError:
        pass
    start = raw.find("{")
    end = raw.rfind("}")
    if start >= 0 and end > start:
        val = json.loads(raw[start : end + 1])
        if isinstance(val, dict):
            return val
    raise ValueError(f"Gemini response was not a JSON object (len={len(text)})")


class GeminiJudgeClient:
    """Thin, reproducible Gemini Developer API JSON judge with runaway spend guard."""

    def __init__(
        self,
        api_key: str | None = None,
        model: str = PINNED_JUDGE_MODEL,
        cap_usd: float = 15.0,
        timeout_s: float = 180.0,
        max_retries: int = 4,
    ) -> None:
        self.api_key = (api_key or os.environ.get("GEMINI_API_KEY") or "").strip()
        if not self.api_key:
            raise RuntimeError(
                "GEMINI_API_KEY is required for Gemini judging (no silent fallback allowed)."
            )
        self.model = model
        self.cap_usd = cap_usd
        self.timeout_s = timeout_s
        self.max_retries = max_retries
        self.spent_usd = 0.0
        self.calls = 0

    def generate_json(
        self,
        prompt: str,
        schema: dict[str, Any],
    ) -> JudgeCallResult:
        if self.spent_usd >= self.cap_usd:
            raise RuntimeError(
                f"Gemini judge spend cap reached (${self.spent_usd:.4f} >= ${self.cap_usd:.2f})"
            )

        prompt_hash = sha256_text(prompt)
        url = f"{GEMINI_API_BASE}/{self.model}:generateContent?key={self.api_key}"
        # Deliberately omit thinkingConfig.thinkingLevel so Gemini uses dynamic auto thinking.
        body = {
            "contents": [{"role": "user", "parts": [{"text": prompt}]}],
            "generationConfig": {
                "temperature": JUDGE_TEMPERATURE,
                "maxOutputTokens": JUDGE_MAX_OUTPUT_TOKENS,
                "responseMimeType": "application/json",
                "responseJsonSchema": _strip_additional_properties(schema),
            },
        }
        payload = json.dumps(body).encode("utf-8")

        last_err: Exception | None = None
        for attempt in range(self.max_retries):
            t0 = time.monotonic()
            req = urllib.request.Request(
                url,
                data=payload,
                headers={"Content-Type": "application/json"},
                method="POST",
            )
            try:
                with urllib.request.urlopen(req, timeout=self.timeout_s) as resp:
                    resp_bytes = resp.read()
                latency_s = time.monotonic() - t0
                data = json.loads(resp_bytes.decode("utf-8"))
                cands = data.get("candidates") or []
                if not cands:
                    raise RuntimeError(f"Gemini returned zero candidates: {data.get('promptFeedback')}")
                cand = cands[0]
                finish_reason = str(cand.get("finishReason") or "UNKNOWN")
                parts = ((cand.get("content") or {}).get("parts")) or []
                text_parts = [
                    str(p.get("text") or "")
                    for p in parts
                    if isinstance(p, dict) and not p.get("thought") and p.get("text")
                ]
                raw_text = "\n".join(text_parts).strip()
                if not raw_text:
                    raise RuntimeError(f"Gemini returned empty text (finishReason={finish_reason})")
                parsed = _parse_json_strict_or_fenced(raw_text)
                usage = data.get("usageMetadata") or {}
                prompt_tok = int(usage.get("promptTokenCount") or 0)
                cand_tok = int(usage.get("candidatesTokenCount") or 0)
                thought_tok = int(usage.get("thoughtsTokenCount") or 0)
                total_tok = int(usage.get("totalTokenCount") or (prompt_tok + cand_tok + thought_tok))
                cost = _estimate_cost(prompt_tok, cand_tok + thought_tok)
                self.spent_usd += cost
                self.calls += 1
                model_returned = str(data.get("modelVersion") or self.model)
                return JudgeCallResult(
                    parsed=parsed,
                    model_requested=self.model,
                    model_returned=model_returned,
                    thinking_mode="auto",
                    prompt_sha256=prompt_hash,
                    finish_reason=finish_reason,
                    prompt_tokens=prompt_tok,
                    candidates_tokens=cand_tok,
                    thoughts_tokens=thought_tok,
                    total_tokens=total_tok,
                    est_cost_usd=round(cost, 6),
                    latency_s=round(latency_s, 3),
                    raw_text=raw_text,
                )
            except urllib.error.HTTPError as exc:
                err_body = ""
                try:
                    err_body = exc.read().decode("utf-8", errors="replace")[:400]
                except Exception:
                    pass
                last_err = RuntimeError(f"HTTP {exc.code}: {err_body}")
                if exc.code in (429, 500, 502, 503, 504) and attempt + 1 < self.max_retries:
                    time.sleep(min(20.0, 2.0 ** (attempt + 1)))
                    continue
                raise last_err from exc
            except Exception as exc:
                last_err = exc
                if attempt + 1 < self.max_retries:
                    time.sleep(min(15.0, 1.5 * (attempt + 1)))
                    continue
                raise
        raise RuntimeError(f"Gemini judge failed after {self.max_retries} attempts: {last_err}")

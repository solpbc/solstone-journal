#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Deterministic synthetic line-crop generator for the solstone OCR script classifier.

Generates labeled synthetic line crops across 9 script classes using ONLY:
  1. Pinned OFL-1.1 / Bitstream Vera fonts (downloaded by URL + SHA-256 at runtime;
     never redistributed).
  2. Public text excerpts strictly from the pinned `train` splits of
     `HuggingFaceFW/fineweb-2` (ODC-By-1.0, excluding wikipedia/wikimedia URLs)
     and `mutiyama/alt` `alt-parallel` `translation.{en,ja,my}` (CC-BY-4.0).
  3. Purely procedural ASCII token compositions (random alphanumeric identifiers,
     numbers, dates, times, hex, semver, paths/URLs, and UI dividers) combined with
     real words sampled from the same split's public corpus pool.

Zero owner data, no text we generated with a language model, zero held-out eval/test splits.
"""

from __future__ import annotations

import argparse
import functools
import hashlib
import io
import json
import math
import random
import re
import string
import subprocess
import urllib.parse
import urllib.request
import zipfile
from pathlib import Path

import numpy as np
import pyarrow.parquet as pq
from PIL import Image, ImageDraw, ImageFilter, ImageFont, features

assert features.check("raqm"), "Pillow RAQM/HarfBuzz support is required"

CLASSES = [
    "latin_num",
    "han",
    "ja_kana",
    "ko_hangul",
    "thai",
    "devanagari",
    "telugu",
    "burmese",
    "other",
]
CLASS_TO_ID = {c: i for i, c in enumerate(CLASSES)}

# Unicode block regexes for strict script classification & line filtering
RE_HANGUL = re.compile(r"[\uAC00-\uD7AF\u1100-\u11FF\u3130-\u318F]")
RE_KANA = re.compile(r"[\u3040-\u309F\u30A0-\u30FF\u31F0-\u31FF\uFF66-\uFF9F]")
RE_KANA_LETTER = re.compile(r"[\u3041-\u3096\u30A1-\u30FA]")
RE_HAN = re.compile(r"[\u3400-\u4DBF\u4E00-\u9FFF\uF900-\uFAFF]")
RE_THAI = re.compile(r"[\u0E00-\u0E7F]")
RE_DEVA = re.compile(r"[\u0900-\u097F]")
RE_TELUGU = re.compile(r"[\u0C00-\u0C7F]")
RE_MYANMAR = re.compile(r"[\u1000-\u109F\uAA60-\uAA7F]")
RE_ARABIC = re.compile(r"[\u0600-\u06FF\u0750-\u077F]")
RE_CYRILLIC = re.compile(r"[\u0400-\u04FF]")
RE_TAMIL = re.compile(r"[\u0B80-\u0BFF]")
RE_GREEK = re.compile(r"[\u0370-\u03FF]")
RE_LATIN = re.compile(r"[A-Za-z\u00C0-\u024F0-9]")

# Purely procedural ASCII identifier / token generators (no authored prose/UI/code phrases)
ASCII_PRINTABLE = "".join(chr(c) for c in range(33, 127))
ASCII_ID_CHARS = string.ascii_lowercase + string.digits
ASCII_UPPER_CHARS = string.ascii_uppercase + string.digits
ASCII_HEX_CHARS = "0123456789abcdef"

# Light, dark, and colored syntax/UI palettes: (bg_rgb, fg_rgb)
PALETTES = [
    ((255, 255, 255), (20, 20, 20)),
    ((250, 250, 252), (32, 35, 42)),
    ((244, 245, 247), (50, 54, 62)),
    ((248, 249, 250), (95, 102, 114)),     # muted light UI
    ((255, 252, 240), (35, 30, 20)),       # warm paper
    ((232, 240, 254), (23, 78, 166)),      # blue light badge
    ((230, 244, 234), (19, 115, 51)),      # green light badge
    ((252, 232, 230), (165, 14, 14)),      # red light badge
    ((24, 24, 27), (242, 242, 245)),       # dark mode
    ((30, 34, 42), (220, 224, 232)),       # editor dark
    ((18, 22, 28), (156, 166, 180)),       # muted dark UI
    ((15, 23, 42), (125, 211, 252)),       # dark terminal cyan
    ((20, 24, 28), (134, 239, 172)),       # dark terminal green
    ((26, 22, 34), (253, 224, 71)),        # dark terminal yellow
    ((28, 24, 24), (252, 165, 165)),       # dark terminal salmon
    ((34, 38, 48), (196, 181, 253)),       # dark syntax purple
    ((37, 99, 235), (255, 255, 255)),      # primary blue button
    ((17, 24, 39), (249, 250, 251)),       # dark header
]


def classify_text_strict(text: str) -> str:
    """Priority-ordered ground-truth script label matching helper dispatch semantics."""
    if RE_HANGUL.search(text):
        return "ko_hangul"
    if RE_KANA.search(text):
        return "ja_kana"
    if RE_THAI.search(text):
        return "thai"
    if RE_DEVA.search(text):
        return "devanagari"
    if RE_TELUGU.search(text):
        return "telugu"
    if RE_MYANMAR.search(text):
        return "burmese"
    if RE_HAN.search(text):
        return "han"
    if RE_ARABIC.search(text) or RE_CYRILLIC.search(text) or RE_TAMIL.search(text) or RE_GREEK.search(text):
        return "other"
    if RE_LATIN.search(text):
        return "latin_num"
    return "other"


def _rand_ident(rng: random.Random, lo: int = 3, hi: int = 8) -> str:
    first = rng.choice(string.ascii_lowercase)
    rest = "".join(rng.choices(ASCII_ID_CHARS, k=rng.randint(lo - 1, hi - 1)))
    return first + rest


def _rand_tag(rng: random.Random, lo: int = 2, hi: int = 5) -> str:
    return "".join(rng.choices(ASCII_UPPER_CHARS, k=rng.randint(lo, hi)))


def _pick_word(rng: random.Random, word_pool: list[str]) -> str:
    if word_pool and rng.random() < 0.55:
        return rng.choice(word_pool)
    return _rand_ident(rng, 3, 8)


def synth_ascii_line(rng: random.Random, word_pool: list[str]) -> str:
    """Procedural numeric/code/URL/path/timestamp line built from RNG + split corpus words."""
    a = _pick_word(rng, word_pool)
    b = _pick_word(rng, word_pool)
    c = _rand_ident(rng, 2, 6)
    ext = "." + "".join(rng.choices(string.ascii_lowercase, k=rng.randint(2, 4)))
    tag = _rand_tag(rng, 2, 5)
    n = rng.randint(1, 9999)
    n2 = rng.randint(0, 99)
    i = rng.randint(0, 99)
    y, m, d = rng.randint(2020, 2029), rng.randint(1, 12), rng.randint(1, 28)
    hh, mm, ss = rng.randint(0, 23), rng.randint(0, 59), rng.randint(0, 59)
    hx = "".join(rng.choices(ASCII_HEX_CHARS, k=rng.choice([4, 8, 12])))
    mode = rng.randint(0, 13)
    if mode == 0:
        return f"https://{a}.{c}/{b}?id={n}&v={i}"
    if mode == 1:
        return f"/{a}/{b}-{n}/{c}_{i}{ext}"
    if mode == 2:
        return f"{a}({i}, {n}) != {b}[{n2}];"
    if mode == 3:
        return f"{a}_{c} = '{b}' // {tag}-{n}"
    if mode == 4:
        return f"{y}-{m:02d}-{d:02d} {hh:02d}:{mm:02d}:{ss:02d} [{tag}] {a}={n}"
    if mode == 5:
        return f"0x{hx} -> {a}.{b}({i}, {n2})"
    if mode == 6:
        return f"{a}_{n}{ext} ({n2}.{i} MB)"
    if mode == 7:
        return f"${n:,}.{n2:02d} ({i}.{rng.randint(0, 9)}%)"
    if mode == 8:
        return f"#{n} {a}/{b} v{i % 9 + 1}.{n2 % 10}.{n % 10}"
    if mode == 9:
        return f"{tag}_{a.upper()}={b}:{n}"
    if mode == 10:
        return f"{a}@{b}.{c} · {hh:02d}:{mm:02d}"
    if mode == 11:
        return f"{a} {b} --{c} && {a} -{c[0]} {b}-{n}"
    if mode == 12:
        return f"{a} --{b}={n} --{c} | {b} -{a[0]} {tag}"
    return f"{c}{''.join(rng.choices(ASCII_PRINTABLE, k=rng.randint(5, 14)))}"


SCRIPT_PATTERNS = {
    "ko_hangul": RE_HANGUL,
    "ja_kana": RE_KANA,
    "han": RE_HAN,
    "thai": RE_THAI,
    "devanagari": RE_DEVA,
    "telugu": RE_TELUGU,
    "burmese": RE_MYANMAR,
}


def slice_keeping_script(text: str, max_len: int, cls: str) -> str:
    """Slice up to max_len chars from text while preserving at least one character of cls."""
    pat = SCRIPT_PATTERNS.get(cls)
    if pat is None or len(text) <= max_len:
        return text[:max_len].strip() or text
    m = pat.search(text)
    if m is None:
        return text[:max_len].strip() or text
    start = max(0, min(m.start() - max_len // 4, len(text) - max_len))
    snip = text[start : start + max_len].strip()
    if pat.search(snip) and classify_text_strict(snip) == cls:
        return snip
    return text


def synth_mixed_line(rng: random.Random, snippet: str, word_pool: list[str]) -> str:
    """Combine a native-script excerpt with procedural ASCII/numeric/corpus-word tokens."""
    mode = rng.randint(0, 9)
    word = _pick_word(rng, word_pool)
    word2 = _pick_word(rng, word_pool)
    tag = _rand_tag(rng, 2, 4)
    ext = "." + "".join(rng.choices(string.ascii_lowercase, k=rng.randint(2, 3)))
    y, m, d = rng.randint(2022, 2028), rng.randint(1, 12), rng.randint(1, 28)
    n = rng.randint(1, 999)
    short = snippet.strip()
    if mode == 0:
        return f"{y}-{m:02d}-{d:02d} {short}{ext}"
    if mode == 1:
        return f"{word} {short} {tag}-{n}"
    if mode == 2:
        return f"{short} ({tag} v{n % 9 + 1}.{n % 10})"
    if mode == 3:
        return f"[{word}] {short}"
    if mode == 4:
        return f"{short} · {rng.randint(1, 23):02d}:{rng.randint(0, 59):02d}"
    if mode == 5:
        return f"https://{word}.{_rand_ident(rng, 2, 4)}/{n} {short}"
    if mode == 6:
        return f"{short} {word.capitalize()}_{n}{ext}"
    if mode == 7:
        return f"{word.capitalize()}{short} {tag} {word2} Q{n % 4 + 1}-{y}"
    if mode == 8:
        return f"{short} {word}_{n}.{_rand_ident(rng, 2, 3)}"
    return f"{word}: {short} #{n}"


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        while True:
            chunk = f.read(65536)
            if not chunk:
                break
            h.update(chunk)
    return h.hexdigest()


def download_verified(url: str, dest: Path, expected_sha256: str | None = None) -> Path:
    import time

    dest.parent.mkdir(parents=True, exist_ok=True)
    if dest.is_file():
        if expected_sha256 is None or sha256_file(dest) == expected_sha256:
            return dest
    last_err: Exception | None = None
    data = b""
    for attempt in range(4):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "solpbc-ocr-classifier-gen/1"})
            with urllib.request.urlopen(req, timeout=90) as resp:
                data = resp.read()
            last_err = None
            break
        except Exception as err:
            last_err = err
            if attempt < 3:
                time.sleep(2.0 * (attempt + 1))
    if last_err is not None:
        raise last_err
    actual = hashlib.sha256(data).hexdigest()
    if expected_sha256 is not None and actual != expected_sha256:
        raise RuntimeError(f"SHA-256 mismatch for {url}: got {actual}, expected {expected_sha256}")
    tmp = dest.with_suffix(dest.suffix + ".part")
    tmp.write_bytes(data)
    tmp.replace(dest)
    return dest


def fetch_all_fonts(manifest: dict, cache_dir: Path) -> tuple[dict[str, dict[str, list[Path]]], dict[str, dict]]:
    """Download all pinned fonts into cache_dir, return font_map[role][script] and exact sha256 pins."""
    font_map: dict[str, dict[str, list[Path]]] = {"train": {}, "eval_holdout": {}}
    pins: dict[str, dict] = {}

    # 1. New Google Fonts families (every file pinned by SHA-256)
    for fam in manifest["new_fonts"]:
        role = fam["role"]
        script = fam["script"]
        for f in fam["files"]:
            assert f.get("sha256"), f"missing sha256 pin for {fam['family']}/{f['filename']}"
            dest = cache_dir / "fonts" / fam["family"] / f["filename"]
            download_verified(f["url"], dest, f["sha256"])
            sha = sha256_file(dest)
            pins[f"{fam['family']}/{f['filename']}"] = {
                "url": f["url"],
                "bytes": dest.stat().st_size,
                "sha256": sha,
                "license": fam["license"],
                "ofl_url": fam["ofl_url"],
                "ofl_sha256": fam["ofl_sha256"],
                "role": role,
                "script": script,
            }
            font_map[role].setdefault(script, []).append(dest)

    # 2. Already-cleared Burmese + Noto Sans/Mono + DejaVu fonts
    cleared = manifest["already_cleared_fonts"]["burmese_and_latin_sources_json"]
    cleared_map = [
        ("notosans.ttf", "train", "latin_num"),
        ("notosansmono.ttf", "train", "latin_num"),
        ("notosansmyanmar.ttf", "train", "burmese"),
        ("notoserifmyanmar.ttf", "train", "burmese"),
        ("Pyidaungsu-2.5.3_Regular.ttf", "train", "burmese"),
        ("Pyidaungsu-2.5.3_Bold.ttf", "train", "burmese"),
        ("tharlon.ttf", "eval_holdout", "burmese"),
    ]
    for key, role, script in cleared_map:
        info = cleared[key]
        dest = cache_dir / "fonts" / "cleared" / key
        download_verified(info["url"], dest, info["sha256"])
        pins[f"cleared/{key}"] = {
            "url": info["url"],
            "bytes": info["bytes"],
            "sha256": info["sha256"],
            "license": info["license"],
            "role": role,
            "script": script,
        }
        font_map[role].setdefault(script, []).append(dest)

    # Padauk zip
    padauk_zip = cache_dir / "fonts" / "cleared" / "padauk.zip"
    download_verified(cleared["padauk.zip"]["url"], padauk_zip, cleared["padauk.zip"]["sha256"])
    with zipfile.ZipFile(padauk_zip) as zf:
        for ttf_name in ("Padauk-Regular.ttf", "Padauk-Bold.ttf"):
            dest = cache_dir / "fonts" / "cleared" / ttf_name
            member = f"Padauk-6.000/{ttf_name}"
            data = zf.read(member)
            assert hashlib.sha256(data).hexdigest() == cleared[ttf_name]["sha256"]
            dest.write_bytes(data)
            font_map["train"].setdefault("burmese", []).append(dest)

    # DejaVu .debs
    for ttf_name, info in manifest["already_cleared_fonts"]["dejavu_fonts2_json"].items():
        deb_name = Path(urllib.parse.urlparse(info["url"]).path).name
        deb_path = cache_dir / "fonts" / "cleared" / deb_name
        download_verified(info["url"], deb_path, info["deb"])
        dest = cache_dir / "fonts" / "cleared" / ttf_name
        if not dest.is_file() or sha256_file(dest) != info["sha256"]:
            extract_dir = cache_dir / "fonts" / "cleared" / f"extract_{ttf_name}"
            extract_dir.mkdir(parents=True, exist_ok=True)
            subprocess.run(["dpkg-deb", "-x", str(deb_path), str(extract_dir)], check=True)
            matches = list(extract_dir.rglob(ttf_name))
            assert matches, f"{ttf_name} not found in {deb_name}"
            data = matches[0].read_bytes()
            assert hashlib.sha256(data).hexdigest() == info["sha256"]
            dest.write_bytes(data)
        font_map["train"].setdefault("latin_num", []).append(dest)
        # DejaVu Sans also covers Cyrillic and Greek for `other`
        if ttf_name == "DejaVuSans.ttf":
            font_map["train"].setdefault("other", []).append(dest)
            font_map["eval_holdout"].setdefault("other", []).append(dest)

    # NotoSans also covers Cyrillic and Greek for `other`
    font_map["train"].setdefault("other", []).append(cache_dir / "fonts" / "cleared" / "notosans.ttf")
    return font_map, pins


def read_hf_parquet_rows(
    repo: str,
    revision: str,
    rel_path: str,
    max_rows: int,
    *,
    translation_lang: str | None = None,
) -> list[tuple[str, str]]:
    """Read up to max_rows (doc_id, plain_text) pairs from a pinned HF parquet via HTTP range.

    - For `mutiyama/alt` `alt-parallel`, reads `translation[translation_lang]` + `SNT.URLID`
      explicitly (plain parallel sentences; never Penn Treebank parse strings).
    - For `HuggingFaceFW/fineweb-2`, reads `text` + `id` + `url` explicitly and skips
      `wikipedia`/`wikimedia` URLs to prevent eval-corpus overlap.
    """
    import fsspec

    url = f"https://huggingface.co/datasets/{repo}/resolve/{revision}/{rel_path}"
    fs = fsspec.filesystem("https")
    rows: list[tuple[str, str]] = []
    with fs.open(url, "rb") as f:
        pf = pq.ParquetFile(f)
        cols = set(pf.schema_arrow.names)
        if translation_lang is not None:
            assert "translation" in cols, f"expected 'translation' column in {repo}/{rel_path}, got {sorted(cols)}"
            id_col = "SNT.URLID" if "SNT.URLID" in cols else None
            read_cols = ["translation"] + ([id_col] if id_col else [])
            for rg_idx in range(pf.num_row_groups):
                table = pf.read_row_group(rg_idx, columns=read_cols)
                translations = table["translation"].to_pylist()
                ids = table[id_col].to_pylist() if id_col else [f"{rel_path}:{rg_idx}:{i}" for i in range(len(translations))]
                for doc_id, tr in zip(ids, translations):
                    if not isinstance(tr, dict):
                        continue
                    s = tr.get(translation_lang)
                    if isinstance(s, str) and s.strip():
                        rows.append((f"{doc_id}:{translation_lang}", s.strip()))
                    if len(rows) >= max_rows:
                        return rows
            return rows

        assert "text" in cols, f"expected 'text' column in {repo}/{rel_path}, got {sorted(cols)}"
        id_col = "id" if "id" in cols else None
        has_url = "url" in cols
        read_cols = ["text"] + ([id_col] if id_col else []) + (["url"] if has_url else [])
        for rg_idx in range(pf.num_row_groups):
            table = pf.read_row_group(rg_idx, columns=read_cols)
            texts = table["text"].to_pylist()
            ids = table[id_col].to_pylist() if id_col else [f"{rel_path}:{rg_idx}:{i}" for i in range(len(texts))]
            urls = table["url"].to_pylist() if has_url else [""] * len(texts)
            for doc_id, text_val, doc_url in zip(ids, texts, urls):
                low_url = (doc_url or "").lower()
                if "wikipedia" in low_url or "wikimedia" in low_url:
                    continue
                if isinstance(text_val, str) and text_val.strip():
                    rows.append((str(doc_id), text_val.strip()))
                if len(rows) >= max_rows:
                    return rows
    return rows


def extract_segments(text: str, script: str, rng: random.Random, max_per_doc: int = 3) -> list[str]:
    """Slice clean realistic single-line spans of length 2..36 chars matching target script."""
    out: list[str] = []
    # Split on newlines and sentence breaks
    parts = [p.strip() for p in re.split(r"[\r\n\t]+", text) if p.strip()]
    rng.shuffle(parts)
    pat = SCRIPT_PATTERNS.get(script)
    for part in parts:
        # Collapse runs of whitespace
        part = re.sub(r"\s+", " ", part).strip()
        if len(part) < 2:
            continue
        # Sample short (2..6), medium (6..18), or full-line (14..38) window
        target_len = rng.choice([3, 4, 6, 8, 12, 16, 22, 30, 36])
        if len(part) > target_len:
            start = rng.randint(0, len(part) - target_len)
            span = part[start : start + target_len].strip()
        else:
            span = part
        if len(span) < 2:
            continue
        if classify_text_strict(span) != script:
            continue
        # Avoid visually ambiguous 1-char segments for non-CJK scripts (e.g. Cyrillic homoglyphs)
        if script == "other":
            non_ascii_other = len(RE_ARABIC.findall(span)) + len(RE_CYRILLIC.findall(span)) + len(RE_TAMIL.findall(span)) + len(RE_GREEK.findall(span))
            if non_ascii_other < 3:
                continue
        elif pat is not None and script not in ("ko_hangul", "ja_kana") and len(pat.findall(span)) < 2:
            continue
        out.append(span)
        if len(out) >= max_per_doc:
            break
    return out


@functools.lru_cache(maxsize=512)
def _load_font(path_str: str, size: int, weight: int | None = None) -> ImageFont.FreeTypeFont:
    fnt = ImageFont.truetype(path_str, size)
    if weight is not None:
        try:
            axes = fnt.get_variation_axes()
            if axes:
                vals = [weight if ax["name"] in (b"Weight", "Weight") else ax["default"] for ax in axes]
                fnt.set_variation_by_axes(vals)
        except Exception:
            pass
    return fnt


def render_crop(
    text: str,
    primary_font_path: Path,
    latin_font_path: Path,
    rng: random.Random,
    is_noise_crop: bool = False,
    vertical_ttb: bool = False,
) -> Image.Image:
    """Render one realistic synthetic screen/PDF line crop with varied size, color, padding, blur."""
    bg, fg = rng.choice(PALETTES)
    # Slight color jitter
    bg = tuple(max(0, min(255, c + rng.randint(-8, 8))) for c in bg)
    fg = tuple(max(0, min(255, c + rng.randint(-12, 12))) for c in fg)

    if is_noise_crop:
        w = rng.randint(24, 240)
        h = rng.randint(14, 40)
        im = Image.new("RGB", (w, h), bg)
        d = ImageDraw.Draw(im)
        kind = rng.randint(0, 3)
        if kind == 0:
            # Horizontal divider / progress bar
            y = rng.randint(h // 3, 2 * h // 3)
            d.line((2, y, w - 2, y), fill=fg, width=rng.randint(1, 3))
        elif kind == 1:
            # Sidebar icon bars (resembling DBNet false positives on chrome)
            for bx in range(4, w - 6, rng.randint(5, 10)):
                d.line((bx, 3, bx, h - rng.randint(3, max(4, h // 2))), fill=fg, width=rng.randint(1, 2))
        elif kind == 2:
            # Rounded icon box
            d.rounded_rectangle((3, 3, min(w - 3, h + 6), h - 3), radius=3, outline=fg, width=2)
        else:
            # Blank / subtle gradient noise
            pass
        if rng.random() < 0.4:
            im = im.filter(ImageFilter.GaussianBlur(rng.uniform(0.3, 1.0)))
        return im

    # Heavy focus on small UI fonts (10..15px) plus regular/header sizes (16..28px)
    size = rng.choices(
        [10, 11, 12, 13, 14, 15, 16, 18, 20, 22, 24, 28],
        weights=[6, 8, 12, 12, 12, 10, 10, 9, 8, 6, 4, 3],
    )[0]
    weight = rng.choice([400, 400, 500, 600, 700])
    pfont = _load_font(str(primary_font_path), size, weight)
    lfont = _load_font(str(latin_font_path), size, weight)

    if vertical_ttb:
        # Render top-to-bottom column, crop to bbox, then rotate 90 deg CCW matching
        # oar-ocr TextCroppingProcessor::new(true) vertical-line orientation.
        vsize = rng.choice([14, 16, 18, 20, 22, 24])
        vfont = _load_font(str(primary_font_path), vsize, weight)
        vtext = text
        canvas = Image.new("RGB", (vsize * 4, vsize * (len(vtext) + 4)), bg)
        vd = ImageDraw.Draw(canvas)
        cx = canvas.width // 2
        y0 = vsize
        vd.text((cx, y0), vtext, font=vfont, fill=fg, direction="ttb", anchor="mt")
        bbox = vd.textbbox((cx, y0), vtext, font=vfont, direction="ttb", anchor="mt")
        # Cover both DBNet-tight (0-2px) and loose (20-40%) vertical column crops
        if rng.random() < 0.60:
            pad_x = rng.randint(0, max(2, round(vsize * 0.14)))
            pad_y = rng.randint(0, max(2, round(vsize * 0.20)))
        else:
            pad_x = max(2, round(vsize * rng.uniform(0.18, 0.42)))
            pad_y = pad_x
        box = (
            max(0, int(bbox[0]) - pad_x),
            max(0, int(bbox[1]) - pad_y),
            min(canvas.width, max(int(bbox[0]) + 8, int(bbox[2]) + pad_x)),
            min(canvas.height, max(int(bbox[1]) + 8, int(bbox[3]) + pad_y)),
        )
        im = canvas.crop(box).transpose(Image.Transpose.ROTATE_90)
        w, h = im.size
    else:
        # Measure total width across ASCII vs non-ASCII runs
        runs = re.findall(r"[\x00-\x7f]+|[^\x00-\x7f]+", text)
        use_latin_for_ascii = rng.random() < 0.75
        total_w = 0.0
        run_fonts = []
        for part in runs:
            fnt = lfont if (part.isascii() and use_latin_for_ascii) else pfont
            run_fonts.append((part, fnt))
            total_w += max(1.0, fnt.getlength(part))

        pad_l = rng.randint(2, max(4, int(size * 0.45)))
        pad_r = rng.randint(2, max(4, int(size * 0.45)))
        pad_t = rng.randint(2, max(4, int(size * 0.40)))
        pad_b = rng.randint(2, max(4, int(size * 0.40)))
        w = max(8, min(1400, int(math.ceil(total_w)) + pad_l + pad_r))
        h = max(10, int(math.ceil(size * 1.35)) + pad_t + pad_b)

        im = Image.new("RGB", (w, h), bg)
        d = ImageDraw.Draw(im)

        x = float(pad_l)
        baseline = pad_t + int(size * 1.02)
        for part, fnt in run_fonts:
            d.text((round(x), baseline), part, font=fnt, fill=fg, anchor="ls")
            x += max(1.0, fnt.getlength(part))

        # Tight DBNet-style ink bounding-box cropping (65% of crops) so sharp crops
        # where glyphs fill 80-100% of crop height match real detector.onnx output,
        # while the remaining 35% retain looser padding for blurred/PDF boxes.
        if rng.random() < 0.65:
            arr_ink = np.asarray(im, dtype=np.int16)
            bg_arr = np.asarray(bg, dtype=np.int16).reshape(1, 1, 3)
            mask = np.abs(arr_ink - bg_arr).max(axis=2) > 12
            ys, xs = np.where(mask)
            if ys.size > 0 and xs.size > 0:
                iy0, iy1 = int(ys.min()), int(ys.max()) + 1
                ix0, ix1 = int(xs.min()), int(xs.max()) + 1
                ink_h = max(6, iy1 - iy0)
                # From 1px tight clip up to 18% top/bottom margin
                mt = rng.randint(-1, max(2, int(ink_h * 0.18)))
                mb = rng.randint(-1, max(2, int(ink_h * 0.18)))
                ml = rng.randint(0, max(3, int(ink_h * 0.28)))
                mr = rng.randint(0, max(3, int(ink_h * 0.28)))
                cx0 = max(0, min(w - 6, ix0 - ml))
                cy0 = max(0, min(h - 6, iy0 - mt))
                cx1 = min(w, max(cx0 + 6, ix1 + mr))
                cy1 = min(h, max(cy0 + 6, iy1 + mb))
                im = im.crop((cx0, cy0, cx1, cy1))
                w, h = im.size
                d = ImageDraw.Draw(im)

        # Optional slight neighboring-line bleed or chrome border
        if rng.random() < 0.10:
            d.line((0, 0, w, 0), fill=fg, width=1)
        if rng.random() < 0.10:
            d.line((0, h - 1, w, h - 1), fill=fg, width=1)

    # Realistic screen / PDF scan degradations while keeping ~45% sharp crops intact
    if rng.random() < 0.16:
        angle = rng.uniform(-2.0, 2.0)
        im = im.rotate(angle, resample=Image.Resampling.BICUBIC, fillcolor=bg, expand=False)
    if rng.random() < 0.35:
        # Simulate 3440->1920 downscale or 10-14px blurry scan
        if rng.random() < 0.25 and h > 14:
            sh = rng.randint(10, 14)
            sw = max(8, round(w * sh / max(1, h)))
        else:
            scale = rng.uniform(0.55, 0.88)
            sw, sh = max(6, int(w * scale)), max(8, int(h * scale))
        im = im.resize((sw, sh), Image.Resampling.BILINEAR).resize((w, h), Image.Resampling.BILINEAR)
    if rng.random() < 0.32:
        im = im.filter(ImageFilter.GaussianBlur(rng.uniform(0.25, 1.35)))
    if rng.random() < 0.20:
        buf = io.BytesIO()
        im.save(buf, format="JPEG", quality=rng.randint(55, 92))
        im = Image.open(buf).convert("RGB")
    if rng.random() < 0.20:
        arr = np.asarray(im, dtype=np.int16)
        noise = np.random.default_rng(rng.randint(0, 2**31 - 1)).integers(-8, 9, size=arr.shape)
        im = Image.fromarray(np.clip(arr + noise, 0, 255).astype(np.uint8), mode="RGB")

    # Occasional tight crop clip (1-2px) matching DBNet box jitter
    if rng.random() < 0.15 and im.width > 12 and im.height > 12:
        dx = rng.randint(0, 2)
        dy = rng.randint(0, 2)
        im = im.crop((dx, dy, im.width - rng.randint(0, 2), im.height - rng.randint(0, 2)))
    return im


def main() -> None:
    ap = argparse.ArgumentParser(description="Generate synthetic line crops for OCR script classifier")
    ap.add_argument("--sources", type=Path, required=True)
    ap.add_argument("--cache-dir", type=Path, required=True)
    ap.add_argument("--out-dir", type=Path, required=True)
    ap.add_argument("--seed", type=int, default=20261226)
    ap.add_argument("--train-per-class", type=int, default=9000)
    ap.add_argument("--val-per-class", type=int, default=1000)
    ap.add_argument("--test-per-class", type=int, default=1200)
    ap.add_argument("--holdout-per-class", type=int, default=1200)
    ap.add_argument("--exclude-truth", type=Path, default=None, help="Optional truth.json of eval screens to strictly exclude")
    args = ap.parse_args()

    manifest = json.loads(args.sources.read_text(encoding="utf-8"))
    rng = random.Random(args.seed)
    excluded_texts: set[str] = set()
    if args.exclude_truth and args.exclude_truth.is_file():
        truth = json.loads(args.exclude_truth.read_text(encoding="utf-8"))
        for meta in truth.values():
            for row in meta.get("lines", []) + meta.get("columns", []):
                excluded_texts.add(row[0].strip())

    font_map, font_pins = fetch_all_fonts(manifest, args.cache_dir)
    args.out_dir.mkdir(parents=True, exist_ok=True)
    (args.out_dir / "font_pins_verified.json").write_text(
        json.dumps(font_pins, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )

    # Pull bounded train-split text pools by script with deterministic document-hash train/val/test split
    fw_rev = manifest["text_corpora"]["fineweb_2"]["revision"]
    alt_rev = manifest["text_corpora"]["alt"]["revision"]

    script_sources: dict[str, list[tuple[str, str, str, str | None]]] = {
        "ko_hangul": [("HuggingFaceFW/fineweb-2", fw_rev, "data/kor_Hang/train/000_00000.parquet", None)],
        "ja_kana": [
            ("HuggingFaceFW/fineweb-2", fw_rev, "data/jpn_Jpan/train/000_00000.parquet", None),
            ("mutiyama/alt", alt_rev, "alt-parallel/train-00000-of-00001.parquet", "ja"),
        ],
        "han": [("HuggingFaceFW/fineweb-2", fw_rev, "data/cmn_Hani/train/000_00000.parquet", None)],
        "thai": [("HuggingFaceFW/fineweb-2", fw_rev, "data/tha_Thai/train/000_00000.parquet", None)],
        "devanagari": [("HuggingFaceFW/fineweb-2", fw_rev, "data/hin_Deva/train/000_00000.parquet", None)],
        "telugu": [("HuggingFaceFW/fineweb-2", fw_rev, "data/tel_Telu/train/000_00000.parquet", None)],
        "burmese": [
            ("HuggingFaceFW/fineweb-2", fw_rev, "data/mya_Mymr/train/000_00000.parquet", None),
            ("mutiyama/alt", alt_rev, "alt-parallel/train-00000-of-00001.parquet", "my"),
        ],
        "latin_num": [
            ("mutiyama/alt", alt_rev, "alt-parallel/train-00000-of-00001.parquet", "en"),
            ("HuggingFaceFW/fineweb-2", fw_rev, "data/spa_Latn/train/000_00000.parquet", None),
            ("HuggingFaceFW/fineweb-2", fw_rev, "data/fra_Latn/train/000_00000.parquet", None),
            ("HuggingFaceFW/fineweb-2", fw_rev, "data/deu_Latn/train/000_00000.parquet", None),
            ("HuggingFaceFW/fineweb-2", fw_rev, "data/ind_Latn/train/000_00000.parquet", None),
        ],
        "other": [
            ("HuggingFaceFW/fineweb-2", fw_rev, "data/arb_Arab/train/000_00000.parquet", None),
            ("HuggingFaceFW/fineweb-2", fw_rev, "data/rus_Cyrl/train/000_00000.parquet", None),
            ("HuggingFaceFW/fineweb-2", fw_rev, "data/tam_Taml/train/000_00000.parquet", None),
            ("HuggingFaceFW/fineweb-2", fw_rev, "data/ell_Grek/train/000_00000.parquet", None),
        ],
    }

    pools: dict[str, dict[str, list[str]]] = {
        sp: {c: [] for c in CLASSES} for sp in ("train", "val", "test")
    }
    for cls, srcs in script_sources.items():
        per_src = max(1500, 6000 // len(srcs))
        for repo, rev, rel, tr_lang in srcs:
            docs = read_hf_parquet_rows(repo, rev, rel, max_rows=per_src, translation_lang=tr_lang)
            for doc_id, text in docs:
                bucket = int(hashlib.sha256(f"{repo}:{rel}:{doc_id}".encode()).hexdigest()[:8], 16) % 10
                split_name = "train" if bucket < 8 else ("val" if bucket == 8 else "test")
                for seg in extract_segments(text, cls, rng, max_per_doc=3):
                    if seg not in excluded_texts:
                        pools[split_name][cls].append(seg)
            tag = f"{rel}[{tr_lang}]" if tr_lang else rel
            print(
                f"loaded {cls:10s} <- {tag}: train={len(pools['train'][cls])} val={len(pools['val'][cls])} test={len(pools['test'][cls])}",
                flush=True,
            )

    # Per-split short Han snippets and ASCII corpus word tokens so val/test never reuse train text
    han_short_by_split = {}
    for sp in ("train", "val", "test"):
        snips = []
        for s in pools[sp]["han"][:2000]:
            han_only = "".join(c for c in s if RE_HAN.match(c))
            if len(han_only) >= 2:
                snips.append(han_only[: rng.randint(1, min(4, len(han_only)))])
        han_short_by_split[sp] = snips
    ascii_words_by_split = {
        sp: list({
            w
            for seg in pools[sp]["latin_num"][:4000]
            for w in re.findall(r"[A-Za-z]{3,12}", seg)
        })
        for sp in ("train", "val", "test")
    }
    for sp in ("train", "val", "test"):
        ascii_words_by_split[sp].sort()

    split_specs = [
        ("train", "train", "train", args.train_per_class),
        ("val", "val", "train", args.val_per_class),
        ("test_seen_fonts", "test", "train", args.test_per_class),
        ("test_holdout_fonts", "test", "eval_holdout", args.holdout_per_class),
    ]

    summary = {}
    for split_out, text_split, font_role, count_per_class in split_specs:
        split_dir = args.out_dir / split_out
        split_dir.mkdir(parents=True, exist_ok=True)
        meta_path = args.out_dir / f"{split_out}.jsonl"
        rows_written = 0
        with meta_path.open("w", encoding="utf-8") as mf:
            for cls in CLASSES:
                cls_fonts = font_map[font_role].get(cls) or font_map["train"][cls]
                lat_fonts = font_map[font_role].get("latin_num") or font_map["train"]["latin_num"]
                pool = pools[text_split][cls]
                assert pool, f"empty text pool for {text_split}/{cls}"
                word_pool = ascii_words_by_split[text_split]
                for idx in range(count_per_class):
                    is_noise = False
                    vertical_ttb = False
                    subtype = "pure"
                    if cls == "latin_num":
                        if rng.random() < 0.50:
                            text = synth_ascii_line(rng, word_pool)
                            subtype = "code_url"
                        else:
                            text = rng.choice(pool)
                    elif cls == "other":
                        if rng.random() < 0.25:
                            text = ""
                            is_noise = True
                            subtype = "chrome_noise"
                        else:
                            text = rng.choice(pool)
                    elif cls == "ko_hangul":
                        r = rng.random()
                        base = rng.choice(pool)
                        if r < 0.22:
                            # Short 1-4 syllable UI button or short phrase
                            hangul_chars = [c for c in base if RE_HANGUL.match(c)]
                            k = rng.randint(1, min(4, max(1, len(hangul_chars))))
                            text = "".join(hangul_chars[:k]) if hangul_chars else base[:3]
                            subtype = "ko_short"
                        elif r < 0.60:
                            # Mixed Korean + ASCII (filename, UI, code) - critical hard positive!
                            hangul_chars = [c for c in base if RE_HANGUL.match(c)]
                            k = rng.randint(2, min(8, max(2, len(hangul_chars))))
                            snip = "".join(hangul_chars[:k]) if hangul_chars else base[:6]
                            text = synth_mixed_line(rng, snip, word_pool)
                            subtype = "ko_mixed_ascii"
                        elif r < 0.74 and han_short_by_split[text_split]:
                            # Mixed Korean + inline Hanja
                            h_snip = rng.choice(han_short_by_split[text_split])
                            ko_snip = slice_keeping_script(base, 14, cls)
                            mid = max(1, len(ko_snip) // 2)
                            text = f"{ko_snip[:mid]}({h_snip}) {ko_snip[mid:]}".strip()
                            subtype = "ko_hanja"
                        else:
                            text = base
                    elif cls == "ja_kana":
                        r = rng.random()
                        base = rng.choice(pool)
                        if r < 0.16:
                            # Short 2-4 char UI button with >=1 unmistakable kana letter (e.g., 次へ)
                            kana_chars = [c for c in base if RE_KANA_LETTER.match(c)]
                            if kana_chars and han_short_by_split[text_split]:
                                text = rng.choice(han_short_by_split[text_split])[: rng.randint(1, 2)] + kana_chars[0]
                            else:
                                text = slice_keeping_script(base, 3, cls)
                            subtype = "ja_short"
                        elif r < 0.34:
                            # Vertical Japanese (tategaki) rotated 90 deg CCW matching oar-ocr cropper
                            text = slice_keeping_script(base, 18, cls)
                            vertical_ttb = True
                            subtype = "ja_vert_ccw90"
                        elif r < 0.56:
                            text = synth_mixed_line(rng, slice_keeping_script(base, 10, cls), word_pool)
                            subtype = "ja_mixed_ascii"
                        else:
                            text = base
                    elif cls == "han":
                        r = rng.random()
                        base = rng.choice(pool)
                        if r < 0.08:
                            text = slice_keeping_script(base, 16, cls)
                            vertical_ttb = True
                            subtype = "han_vert_ccw90"
                        elif r < 0.30:
                            text = synth_mixed_line(rng, slice_keeping_script(base, 10, cls), word_pool)
                            subtype = "han_mixed_ascii"
                        else:
                            text = base
                    else:
                        base = rng.choice(pool)
                        pat = SCRIPT_PATTERNS.get(cls)
                        script_chars = [c for c in base if pat.match(c)] if pat else []
                        if rng.random() < 0.18 and len(script_chars) >= 4:
                            snip = slice_keeping_script(base, 14, cls)
                            if len([c for c in snip if pat.match(c)]) >= 4:
                                text = synth_mixed_line(rng, snip, word_pool)
                                subtype = f"{cls}_mixed_ascii"
                            else:
                                text = base
                        else:
                            text = base

                    if not is_noise:
                        assert classify_text_strict(text) == cls, f"label drift: {cls} != {classify_text_strict(text)} for {text!r}"

                    # Select matching font: CJK-complete Noto for ko_hanja (avoids missing Hanja glyphs),
                    # and script-specific font for `other` (Arabic vs Tamil vs Cyrillic/Greek).
                    if subtype == "ko_hanja":
                        noto_kr = [p for p in font_map["train"]["ko_hangul"] if "Noto" in p.name]
                        fpath = rng.choice(noto_kr) if noto_kr else rng.choice(cls_fonts)
                    elif cls == "other" and not is_noise:
                        if RE_ARABIC.search(text):
                            fpath = next((p for p in font_map["train"]["other"] if "Arabic" in p.name), cls_fonts[0])
                        elif RE_TAMIL.search(text):
                            fpath = next((p for p in font_map["train"]["other"] if "Tamil" in p.name), cls_fonts[0])
                        else:
                            fpath = next((p for p in cls_fonts if "Arabic" not in p.name and "Tamil" not in p.name), cls_fonts[0])
                    else:
                        fpath = rng.choice(cls_fonts)

                    lpath = rng.choice(lat_fonts)
                    crop = render_crop(text, fpath, lpath, rng, is_noise_crop=is_noise, vertical_ttb=vertical_ttb)
                    fname = f"{cls}_{idx:05d}.png"
                    crop.save(split_dir / fname)
                    mf.write(
                        json.dumps(
                            {
                                "file": f"{split_out}/{fname}",
                                "label": cls,
                                "label_id": CLASS_TO_ID[cls],
                                "subtype": subtype,
                                "font": fpath.name,
                                "w": crop.width,
                                "h": crop.height,
                            },
                            ensure_ascii=False,
                        )
                        + "\n"
                    )
                    rows_written += 1
        summary[split_out] = rows_written
        print(f"generated {split_out}: {rows_written} crops", flush=True)

    (args.out_dir / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

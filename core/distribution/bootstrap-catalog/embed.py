#!/usr/bin/env python3
"""Rewrite the marked catalog block in install.sh from the locale text files.

Stdlib only. The runtime in install.sh does not call this program.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent
INSTALL = ROOT.parent / "install.sh"
BEGIN = "# BEGIN bootstrap catalog"
END = "# END bootstrap catalog"
LOCALES = (
    "en-US",
    "es-419",
    "de",
    "it",
    "te",
    "th",
    "hi",
    "my",
    "zh-Hans",
    "fr",
    "pt-BR",
    "id",
    "ja",
    "ko",
    "mr",
    "vi",
)


def parse_catalog(path):
    items = []
    seen = set()
    for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line or line.startswith("#"):
            continue
        if "=" not in line:
            raise SystemExit(f"{path}:{lineno}: missing '='")
        msg_id, text = line.split("=", 1)
        if not msg_id or any(ch in msg_id for ch in " \t:'\"$*`\\{}()"):
            raise SystemExit(f"{path}:{lineno}: bad id")
        if "\n" in text or "\r" in text:
            raise SystemExit(f"{path}:{lineno}: newline in text")
        if msg_id in seen:
            raise SystemExit(f"{path}:{lineno}: duplicate {msg_id}")
        seen.add(msg_id)
        items.append((msg_id, text))
    if not items:
        raise SystemExit(f"{path}: empty")
    return items


def placeholder_counts(text):
    return tuple(text.count("{" + str(n) + "}") for n in (1, 2, 3))


# These four marks are spelled as printf octal. ShellCheck SC1112 treats a
# Unicode quotation mark in the generated script as a mistyped ASCII quote.
# The catalog file keeps the real character; only the embedded source changes.
_UNICODE_QUOTES = {
    "\u2018": r"\342\200\230",
    "\u2019": r"\342\200\231",
    "\u201c": r"\342\200\234",
    "\u201d": r"\342\200\235",
}


def sh_single(text):
    return "'" + text.replace("'", "'\\''") + "'"


def sh_quote(text):
    parts = []
    buf = []

    def flush():
        if buf:
            parts.append(sh_single("".join(buf)))
            buf.clear()

    for ch in text:
        octal = _UNICODE_QUOTES.get(ch)
        if octal is None:
            buf.append(ch)
            continue
        flush()
        parts.append("\"$(printf '" + octal + "')\"")
    flush()
    if not parts:
        return "''"
    return "".join(parts)


def render(catalogs):
    lines = [
        BEGIN,
        "# generated; do not edit",
        "bootstrap_lookup() {",
        "\t_bs_lookup=",
        '\tcase "$1:$2" in',
    ]
    for tag, items in catalogs:
        for msg_id, text in items:
            lines.append(f"\t{tag}:{msg_id})")
            lines.append(f"\t\t_bs_lookup={sh_quote(text)}")
            lines.append("\t\t;;")
    lines.extend(
        [
            "\t*)",
            "\t\treturn 1",
            "\t\t;;",
            "\tesac",
            "}",
            END,
            "",
        ]
    )
    return "\n".join(lines)


def replace_block(src, block):
    lines = src.splitlines(keepends=True)
    start = None
    end = None
    for index, line in enumerate(lines):
        if start is None and line.startswith(BEGIN):
            start = index
        elif start is not None and line.startswith(END):
            end = index
            break
    if start is None or end is None:
        raise SystemExit("catalog markers missing in install.sh")
    return "".join(lines[:start]) + block + "".join(lines[end + 1 :])


def main(argv):
    partial = "--partial" in argv
    files = {
        path.stem: path
        for path in ROOT.glob("*.txt")
        if path.name != "english-kept.txt"
    }
    unknown = sorted(set(files) - set(LOCALES))
    if unknown:
        raise SystemExit("unknown locale files: " + ", ".join(unknown))
    if "en-US" not in files:
        raise SystemExit("missing en-US")
    wanted = [tag for tag in LOCALES if tag in files] if partial else list(LOCALES)
    missing = [tag for tag in wanted if tag not in files]
    if missing:
        raise SystemExit("missing locale files: " + ", ".join(missing))
    parsed = [(tag, parse_catalog(files[tag])) for tag in wanted]
    en_ids = [msg_id for msg_id, _text in parsed[0][1]]
    en_text = dict(parsed[0][1])
    for tag, items in parsed:
        ids = [msg_id for msg_id, _text in items]
        if ids != en_ids:
            raise SystemExit(f"{tag}: id set or order differs from en-US")
        for msg_id, text in items:
            if placeholder_counts(text) != placeholder_counts(en_text[msg_id]):
                raise SystemExit(f"{tag}: {msg_id}: placeholder count differs")
    updated = replace_block(INSTALL.read_text(encoding="utf-8"), render(parsed))
    current = INSTALL.read_text(encoding="utf-8")
    if updated != current:
        INSTALL.write_text(updated, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

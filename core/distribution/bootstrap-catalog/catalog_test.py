#!/usr/bin/env python3
"""Pty and catalog checks for the journal bootstrap languages.

Invoked by core/distribution/install.test.sh. Prints "ok <name>" or
"FAIL <name>: <detail>" and exits 0 after reporting. A crash exits 1.
"""

import argparse
import io
import json
import os
import shutil
import subprocess
import sys
import tarfile
import tempfile
import threading
from pathlib import Path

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
CODES = {
    "standalone-retired": "standalone-retired",
    "package-route": "package-route",
    "upgrade-missing": "upgrade-not-installed",
    "downgrade": "downgrade-refused",
    "newer-release": "candidate-invalid",
    "version-compare": "version-order-unknown",
    "home-unset": "unsupported-platform",
    "macos-app": "unsupported-platform",
    "os-name": "unsupported-platform",
    "arch-name": "unsupported-platform",
    "prefix-not-dir": "route-unknown",
    "prefix-dot-segments": "route-unknown",
    "prefix-unwritable": "route-unknown",
    "not-ours": "route-unknown",
    "both-routes": "route-unknown",
    "version-not-dir": "route-unknown",
    "version-provenance": "route-unknown",
    "lane-receipt": "lane-unknown",
    "lock-stale": "route-busy",
    "lock-acquired": "route-busy",
    "lock-held": "route-busy",
    "path-changed": "route-busy",
    "path-changed-leave": "route-busy",
    "versions-changed": "route-busy",
    "unfinished-clear": "route-busy",
    "unknown-argument": "release-invalid",
    "installer-outdated": "installer-outdated",
    "flip-unrestored": "setup-failed",
    "setup-unrestored": "setup-failed",
    "setup-refused": "setup-failed",
    "setup-pending": "setup-failed",
    "receipt-pending": "receipt-invalid",
    "prune-retry": "prune-unsafe",
    "libc-undetermined": "libc-undetermined",
    "glibc-too-old": "glibc-too-old",
    "cxx-missing": "cxx-runtime-missing",
    "cxx-too-old": "cxx-runtime-too-old",
    "libgomp-missing": "runtime-library-missing",
    "libgcc-missing": "runtime-library-missing",
    "libz-missing": "runtime-library-missing",
}


def shell_chunks(text):
    i = 0
    n = len(text)
    while i < n:
        ch = text[i]
        if ch == "'":
            i += 1
            buf = []
            while i < n:
                if text.startswith("'\\''", i):
                    buf.append("'")
                    i += 4
                    continue
                if text[i] == "'":
                    i += 1
                    break
                buf.append(text[i])
                i += 1
            yield "".join(buf)
            continue
        if ch == '"':
            i += 1
            buf = []
            while i < n:
                if text[i] == "\\" and i + 1 < n:
                    buf.append(text[i + 1])
                    i += 2
                    continue
                if text[i] == '"':
                    i += 1
                    break
                buf.append(text[i])
                i += 1
            yield "".join(buf)
            continue
        i += 1


def only_expansion(value):
    if len(value) < 2 or value[0] != "$":
        return False
    if value[1] == "{":
        depth = 1
        i = 2
        while i < len(value) and depth:
            if value[i] == "{":
                depth += 1
            elif value[i] == "}":
                depth -= 1
            i += 1
        return depth == 0 and i == len(value)
    i = 1
    if not (value[i].isalpha() or value[i] == "_"):
        return False
    i += 1
    while i < len(value) and (value[i].isalnum() or value[i] == "_"):
        i += 1
    return i == len(value)


def interesting(value):
    if not value or value.startswith("$(") or only_expansion(value):
        return False
    return any(ch.isalpha() for ch in value)


def strip_marked(src, begin, end):
    lines = src.splitlines(keepends=True)
    out = []
    skipping = False
    for line in lines:
        if not skipping and line.startswith(begin):
            skipping = True
            continue
        if skipping:
            if line.startswith(end):
                skipping = False
            continue
        out.append(line)
    return "".join(out)


def extract_kept(src):
    found = []
    seen = set()

    def add(value):
        if not interesting(value) or value in seen:
            return
        seen.add(value)
        found.append(value)

    body = strip_marked(src, "# BEGIN bootstrap catalog", "# END bootstrap catalog")
    for raw in body.splitlines():
        if "bootstrap_text " in raw or "bootstrap_line " in raw:
            continue
        stripped = raw.strip()
        chunks = list(shell_chunks(stripped))
        idx = 0
        while True:
            at = stripped.find("printf", idx)
            if at < 0:
                break
            before_ok = at == 0 or not (stripped[at - 1].isalnum() or stripped[at - 1] == "_")
            after_ok = at + 6 < len(stripped) and stripped[at + 6] in " \t"
            idx = at + 6
            if not (before_ok and after_ok):
                continue
            rest = list(shell_chunks(stripped[at + 6 :]))
            if not rest:
                continue
            fmt = rest[0]
            shown = fmt[:-2] if fmt.endswith("\\n") else fmt
            if " " in shown and any(c.isalpha() for c in shown) and shown not in ("%s",):
                add(shown)
            if fmt in ("%s", "%s\\n") and len(rest) > 1:
                add(rest[1])
        if (
            stripped.startswith("refuse ")
            or stripped.startswith("refuse_floor ")
            or " refuse " in stripped
            or " refuse_floor " in stripped
            or stripped.startswith("REFUSAL_HINT=")
        ):
            if chunks:
                add(chunks[-1])
    return found


def _quoted_pieces(line):
    """Yield (quote, text) for shell quotes. Double quotes keep printf escapes."""
    i = 0
    n = len(line)
    while i < n:
        ch = line[i]
        if ch not in "'\"":
            i += 1
            continue
        quote = ch
        i += 1
        buf = []
        while i < n:
            if quote == "'" and line.startswith("'\\''", i):
                buf.append("'")
                i += 4
                continue
            if quote == '"' and line[i] == "\\" and i + 1 < n:
                nxt = line[i + 1]
                if nxt in "$`\"\\":
                    buf.append(nxt)
                    i += 2
                    continue
                if nxt == "\n":
                    i += 2
                    continue
                buf.append("\\")
                i += 1
                continue
            if line[i] == quote:
                i += 1
                break
            buf.append(line[i])
            i += 1
        yield quote, "".join(buf)


def _slot_values(text):
    """Replace each distinct shell expansion with {1}, {2}, ... in first-seen order."""
    out = []
    seen = {}
    i = 0
    while i < len(text):
        end = None
        if text.startswith("$(", i) or text.startswith("${", i):
            open_ch = text[i + 1]
            close_ch = ")" if open_ch == "(" else "}"
            depth = 1
            end = i + 2
            while end < len(text) and depth:
                if text[end] == open_ch:
                    depth += 1
                elif text[end] == close_ch:
                    depth -= 1
                end += 1
        elif text[i] == "$" and i + 1 < len(text) and (text[i + 1].isalnum() or text[i + 1] == "_"):
            end = i + 2
            while end < len(text) and (text[end].isalnum() or text[end] == "_"):
                end += 1
        if end is None:
            out.append(text[i])
            i += 1
            continue
        key = text[i:end]
        if key not in seen:
            seen[key] = len(seen) + 1
        out.append("{" + str(seen[key]) + "}")
        i = end
    return "".join(out)


def _printf_text(fmt):
    """Interpret a printf format the way the shell does, with {n} for each %s."""
    out = []
    i = 0
    slot = 0
    while i < len(fmt):
        if fmt[i] == "\\" and i + 1 < len(fmt):
            nxt = fmt[i + 1]
            if nxt == "n":
                out.append("\n")
                i += 2
                continue
            if nxt == "\\":
                out.append("\\")
                i += 2
                continue
            if nxt in "01234567":
                end = i + 1
                while end < len(fmt) and end < i + 4 and fmt[end] in "01234567":
                    end += 1
                out.append(chr(int(fmt[i + 1 : end], 8)))
                i = end
                continue
            out.append(nxt)
            i += 2
            continue
        if fmt.startswith("%%", i):
            out.append("%")
            i += 2
            continue
        if fmt.startswith("%s", i):
            slot += 1
            out.append("{" + str(slot) + "}")
            i += 2
            continue
        out.append(fmt[i])
        i += 1
    text = "".join(out)
    if text.endswith("\n"):
        text = text[:-1]
    return text


def previous_owner_sentences(src):
    """Sentences the pinned script prints, with {n} standing in for inserted values.

    A printf format is read the way printf prints it, so octal apostrophes and
    trailing newlines match the line an owner sees. A reason passed as one
    literal into a shared refusal is composed with that refusal's suffix.
    """
    joined = []
    pending = ""
    for line in src.splitlines():
        pending = (pending + line.strip()) if pending else line
        if pending.rstrip().endswith("\\"):
            pending = pending.rstrip()[:-1]
            continue
        joined.append(pending)
        pending = ""
    if pending:
        joined.append(pending)

    found = set()
    for line in joined:
        if line.strip().startswith("#"):
            continue
        for _quote, body in _quoted_pieces(line):
            text = _slot_values(body)
            found.add(text)
            if "%s" in body or "\\" in body:
                found.add(_printf_text(text))
            if text.startswith("{1} "):
                found.add(text[len("{1} ") :])

    prefixes = []
    for line in joined:
        stripped = line.strip()
        if stripped.startswith('refuse_after_rollback_failure "'):
            prefixes.append(stripped.split('"', 2)[1])
    marker = "${_reason}; the previous current target could not be restored; inspect ${CURRENT},"
    for line in joined:
        if marker not in line:
            continue
        template = _slot_values(marker + line.split(marker, 1)[1].split('"', 1)[0])
        if not template.startswith("{1}"):
            continue
        suffix = template[len("{1}") :]
        suffix = suffix.replace("{2}", "{1}").replace("{3}", "{2}")
        for prefix in prefixes:
            found.add(prefix + suffix)
    return found


_UNICODE_QUOTES = ("\u2018", "\u2019", "\u201c", "\u201d")


def embedded_lookup(src, tag, msg_id):
    needle = f"\t{tag}:{msg_id})\n"
    start = src.find(needle)
    if start < 0:
        return None
    line = src[start + len(needle) :].split("\n", 1)[0]
    prefix = "\t\t_bs_lookup="
    if not line.startswith(prefix):
        return None
    return line[len(prefix) :]


def fill(template, args):
    out = template
    for index, arg in enumerate(args, 1):
        out = out.replace("{" + str(index) + "}", arg)
    return out


def which(name):
    for directory in os.environ.get("PATH", "").split(":"):
        if not directory:
            continue
        path = os.path.join(directory, name)
        if os.path.isfile(path) and os.access(path, os.X_OK):
            return path
    raise SystemExit(f"missing tool {name}")


def write_exe(path, body):
    Path(path).write_text(body, encoding="utf-8")
    os.chmod(path, 0o755)


def run_pty(argv, env, mode, capture_path=None):
    import pty

    master, slave = pty.openpty()
    slave_name = os.ttyname(slave)
    pid = os.fork()
    if pid == 0:
        try:
            os.setsid()
            os.close(master)
            tty_fd = os.open(slave_name, os.O_RDWR)
            os.close(slave)
            if mode == "stderr_file":
                os.dup2(tty_fd, 0)
                out = os.open(capture_path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o644)
                os.dup2(out, 1)
                os.dup2(out, 2)
                os.close(out)
            elif mode == "stdout_file":
                os.dup2(tty_fd, 0)
                out = os.open(capture_path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o644)
                os.dup2(out, 1)
                os.close(out)
                os.dup2(tty_fd, 2)
            elif mode == "joined_stderr":
                os.dup2(tty_fd, 0)
                os.dup2(tty_fd, 2)
                os.dup2(2, 1)
            elif mode == "stdin_pipe":
                read_end, write_end = os.pipe()
                os.close(write_end)
                os.dup2(read_end, 0)
                os.close(read_end)
                os.dup2(tty_fd, 1)
                os.dup2(tty_fd, 2)
            else:
                os.dup2(tty_fd, 0)
                os.dup2(tty_fd, 1)
                os.dup2(tty_fd, 2)
            if tty_fd > 2:
                os.close(tty_fd)
            os.execvpe(argv[0], argv, env)
        except Exception:
            os._exit(127)
    os.close(slave)
    chunks = []

    def reader():
        while True:
            try:
                data = os.read(master, 4096)
            except OSError:
                break
            if not data:
                break
            chunks.append(data)

    thread = threading.Thread(target=reader)
    thread.start()
    _pid, status = os.waitpid(pid, 0)
    os.close(master)
    thread.join()
    code = os.waitstatus_to_exitcode(status)
    if mode in ("stderr_file", "stdout_file"):
        text = Path(capture_path).read_text(encoding="utf-8", errors="replace")
    else:
        text = b"".join(chunks).decode("utf-8", errors="replace")
    return code, text


class Driver:
    def __init__(self, args):
        self.args = args
        self.root = Path(args.root)
        self.base = Path(args.base)
        self.install = args.install
        self.bootstrap = args.bootstrap
        self.archive = args.archive
        self.sha = args.sha
        self.release = args.release
        self.catalog = self.root / "core" / "distribution" / "bootstrap-catalog"
        self.script = self.root / "core" / "distribution" / "install.sh"
        self.results = []
        self.n = 0
        self.cats = {}
        self.tools = {
            name: which(name)
            for name in ("awk", "mv", "ln", "rm", "sed", "sha256sum", "mkdir", "readlink", "sh")
        }

    def ok(self, name):
        self.results.append(("ok", name, ""))
        print(f"ok {name}", flush=True)

    def fail(self, name, detail):
        detail = detail.replace("\n", " | ")
        if len(detail) > 500:
            detail = detail[:500] + "..."
        self.results.append(("FAIL", name, detail))
        print(f"FAIL {name}: {detail}", flush=True)

    def check(self, name, problem):
        if problem:
            self.fail(name, problem)
        else:
            self.ok(name)

    def fresh(self, kind):
        self.n += 1
        path = self.base / f"cat-{self.n}-{kind}"
        path.mkdir(parents=True)
        return path

    def env(self, **extra):
        env = os.environ.copy()
        for key in (
            "SOLSTONE_INSTALL_LANG",
            "SOLSTONE_LOCALE",
            "LC_ALL",
            "LC_CTYPE",
            "LC_MESSAGES",
            "LANG",
            "LANGUAGE",
        ):
            env.pop(key, None)
        env["LC_ALL"] = "C.UTF-8"
        for key, value in extra.items():
            if value is None:
                env.pop(key, None)
            else:
                env[key] = value
        return env

    def load_catalogs(self):
        for tag in LOCALES:
            mapping = {}
            for line in (self.catalog / f"{tag}.txt").read_text(encoding="utf-8").splitlines():
                msg_id, text = line.split("=", 1)
                mapping[msg_id] = text
            self.cats[tag] = mapping

    def sentence(self, tag, msg_id, args):
        return fill(self.cats[tag][msg_id], args)

    def absent_ok(self, text, tag, msg_id, args):
        expected = self.sentence(tag, msg_id, args)
        english = self.sentence("en-US", msg_id, args)
        if expected == english:
            return None
        if english in text:
            return f"english present for {msg_id}"
        return None

    def has_sentence(self, text, tag, msg_id, args):
        expected = self.sentence(tag, msg_id, args)
        if expected not in text:
            return f"missing {msg_id}: {expected!r}"
        return self.absent_ok(text, tag, msg_id, args)

    def has_refuse(self, text, tag, msg_id, args):
        detail = self.sentence(tag, msg_id, args)
        code = CODES[msg_id]
        line = f"{code}: {detail}"
        if line not in text:
            return f"missing refusal {line!r}"
        return self.absent_ok(text, tag, msg_id, args)

    def run(self, argv, env, mode="both"):
        capture = None
        if mode in ("stderr_file", "stdout_file"):
            capture = str(self.fresh("capture") / "out")
        return run_pty(argv, env, mode, capture)

    def install_argv(self, prefix, extra=(), script=None):
        command = [
            script or self.install,
            "--prefix",
            str(prefix),
            "--archive",
            self.archive,
            "--sha256",
            self.sha,
            "--release",
            self.release,
        ]
        command.extend(extra)
        return command

    def build_archive(self, version, setup, spy=""):
        dest_dir = self.fresh(f"tar-{version}")
        archive = dest_dir / "tree.tar.gz"
        stage_name = "bin"
        journal = self._journal_script(version, setup, spy)
        solstone = self._solstone_script(version, spy)
        with tarfile.open(archive, "w:gz") as tar:
            self._add_bytes(tar, f"{stage_name}/journal", journal)
            self._add_bytes(tar, f"{stage_name}/solstone", solstone)
        sha = dest_dir / "tree.sha256"
        subprocess.check_call(["sha256sum", str(archive)], stdout=sha.open("w"))
        release = dest_dir / "tree.release"
        release.write_text(
            "\n".join(
                [
                    "product=solstone-journal",
                    f"version={version}",
                    f"target={self.args.target}",
                    "commit=" + "a" * 40,
                    "lock_sha256=" + "b" * 64,
                    "upgrade_epoch=journal-v2",
                    "retention_window=3",
                    "min_bootstrap_revision=6",
                    "bootstrap_contract_version=2",
                    f"bootstrap_filename=solstone-journal-{version}-install.sh",
                    "state_reader_min=1.0.0",
                    f"state_reader_max={version}",
                    "",
                ]
            ),
            encoding="utf-8",
        )
        return str(archive), str(sha), str(release)

    def _add_bytes(self, tar, name, content):
        data = content.encode("utf-8")
        info = tarfile.TarInfo(name)
        info.size = len(data)
        info.mode = 0o755
        info.mtime = 0
        tar.addfile(info, io.BytesIO(data))

    def _spy_line(self, spy):
        if not spy:
            return ""
        return (
            "{\n"
            "printf 'cmd'\n"
            "printf ' %s' \"$0\" \"$@\"\n"
            "printf '\\n'\n"
            "env\n"
            "printf '\\n#END\\n'\n"
            f"}} >> \"{spy}\"\n"
        )

    def _journal_script(self, version, setup, spy):
        spy_line = self._spy_line(spy)
        return f"""#!/bin/sh
if [ "${{1:-}}" = "--version" ]; then
{spy_line}	_dir=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
	_ver={version}
	if [ -f "$_dir/.release" ]; then
		_ver=$(awk -F= '$1=="version"{{print $2}}' "$_dir/.release")
	fi
	printf 'journal (solstone) %s\\n' "$_ver"
	exit 0
fi
if [ "${{1:-}}" = settings ]; then
{spy_line}	printf '{{\\n  "dashboard_url": "http://localhost:%s"\\n}}\\n' "${{SOLSTONE_FIXTURE_PORT:-6123}}"
	exit 0
fi
if [ "${{1:-}}" = open ]; then
{spy_line}	exit "${{SOLSTONE_OPEN_EXIT:-0}}"
fi
{spy_line}{setup}
"""

    def _solstone_script(self, version, spy):
        spy_line = self._spy_line(spy)
        return f"""#!/bin/sh
if [ "${{1:-}}" = "--version" ]; then
{spy_line}	_dir=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
	_ver={version}
	if [ -f "$_dir/.release" ]; then
		_ver=$(awk -F= '$1=="version"{{print $2}}' "$_dir/.release")
	fi
	printf 'solstone %s\\n' "$_ver"
	exit 0
fi
if [ "${{1:-}}" = journal ]; then
	shift
	exec "$(dirname "$0")/journal" "$@"
fi
exit 0
"""

    def signed_env_install(self, prefix, archive, sha, release, extra, env, mode="both"):
        argv = [
            self.install,
            "--prefix",
            str(prefix),
            "--archive",
            archive,
            "--sha256",
            sha,
            "--release",
            release,
            *extra,
        ]
        return self.run(argv, env, mode)

    def pinned_english(self, en_text):
        pin_path = self.catalog / "previous-sentences.jsonl"
        id_path = self.catalog / "en-US-expected.json"
        if not pin_path.is_file() or not id_path.is_file():
            self.check("english catalog matches the previous script", "missing pin")
            return
        try:
            sentences = [
                json.loads(line)
                for line in pin_path.read_text(encoding="utf-8").splitlines()
                if line
            ]
            pinned = json.loads(id_path.read_text(encoding="utf-8"))["sentences"]
        except (OSError, json.JSONDecodeError, KeyError, TypeError) as exc:
            self.check("english catalog matches the previous script", f"pin unreadable {exc}")
            return
        plain = ("\n".join(sorted(sentences)) + "\n").encode("utf-8")
        problems = []
        if len(sentences) != 562:
            problems.append(f"count {len(sentences)}")
        if len(plain) != 21614:
            problems.append(f"bytes {len(plain)}")
        newline_count = sum(1 for sentence in sentences if "\n" in sentence)
        if newline_count != 3:
            problems.append(f"newlines {newline_count}")
        universe = set(sentences)
        named = [
            msg_id
            for msg_id, text in en_text.items()
            if text not in universe or pinned.get(msg_id) != text
        ]
        if named:
            problems.append(", ".join(named))
        self.check("english catalog matches the previous script", "; ".join(problems) or None)

    def static_checks(self):
        names = sorted(
            path.stem
            for path in self.catalog.glob("*.txt")
            if path.name != "english-kept.txt"
        )
        self.check(
            "catalog locales",
            None if names == sorted(LOCALES) else f"locales {names}",
        )
        en_lines = (self.catalog / "en-US.txt").read_text(encoding="utf-8").splitlines()
        en_ids = [line.split("=", 1)[0] for line in en_lines]
        en_text = dict(line.split("=", 1) for line in en_lines)
        self.load_catalogs()
        problems = []
        for tag in LOCALES:
            ids = list(self.cats[tag])
            if ids != en_ids:
                problems.append(f"{tag} id order")
                continue
            for msg_id in en_ids:
                for number in ("1", "2", "3"):
                    token = "{" + number + "}"
                    if en_text[msg_id].count(token) != self.cats[tag][msg_id].count(token):
                        problems.append(f"{tag} {msg_id} {{{number}}}")
        self.check("catalog ids and placeholders", "; ".join(problems) or None)
        capped = [
            f"{tag} {msg_id}"
            for tag in LOCALES
            for msg_id, text in self.cats[tag].items()
            if "Journal" in text
        ]
        self.check("command name stays lowercase journal", "; ".join(capped) or None)
        prefix_gaps = [
            tag
            for tag in LOCALES
            if self.cats[tag]["models-unfinished"].count("setup-failed:") != 1
            or not self.cats[tag]["models-unfinished"].startswith("setup-failed: ")
        ]
        self.check(
            "every models line keeps setup-failed",
            None if not prefix_gaps else " ".join(prefix_gaps),
        )
        src = self.script.read_text(encoding="utf-8")
        self.check(
            "no install-skipping probe",
            None
            if "SOLSTONE_BOOTSTRAP_CATALOG" not in src
            else "probe variable is in the bootstrap",
        )
        body = strip_marked(src, "# BEGIN bootstrap catalog", "# END bootstrap catalog")
        missing = []
        for msg_id in en_ids:
            if f"bootstrap_text {msg_id}" not in body and f"bootstrap_line out {msg_id}" not in body and f"bootstrap_line err {msg_id}" not in body:
                missing.append(msg_id)
        self.check("catalog ids are referenced", ", ".join(missing) or None)
        kept_path = self.catalog / "english-kept.txt"
        got = extract_kept(src)
        kept = kept_path.read_text(encoding="utf-8").splitlines()
        self.check(
            "english allowlist",
            None if got == kept else f"extracted {len(got)} kept {len(kept)}",
        )
        self.pinned_english(en_text)
        driver_src = Path(__file__).read_text(encoding="utf-8")
        token = "g" + "it"
        quoted = ('"' + token + '"', "'" + token + "'")
        self.check(
            "catalog driver does not invoke git",
            None if all(needle not in driver_src for needle in quoted) else "git argument",
        )
        sys.path.insert(0, str(self.catalog))
        import embed

        before = self.script.read_bytes()
        try:
            embed.main([])
            after = self.script.read_bytes()
        finally:
            if self.script.read_bytes() != before:
                self.script.write_bytes(before)
        self.check("embed is stable", None if before == after else "embed rewrote install.sh")
        src = self.script.read_text(encoding="utf-8")
        block = src.split("# BEGIN bootstrap catalog\n", 1)[1].split("# END bootstrap catalog", 1)[0]
        quoted_marks = [f"U+{ord(ch):04X}" for ch in _UNICODE_QUOTES if ch in block]
        self.check(
            "generated catalog has no unicode quotes",
            None if not quoted_marks else " ".join(quoted_marks),
        )
        quoted = embedded_lookup(src, "fr", "models-unfinished")
        expected = self.cats["fr"]["models-unfinished"]
        problem = None
        if quoted is None:
            problem = "missing french assignment"
        elif any(ch in quoted for ch in _UNICODE_QUOTES):
            problem = "unicode quote in assignment"
        elif "\u2019" not in expected:
            problem = "french catalog lost its apostrophe"
        else:
            # /bin/sh is the bootstrap's shell. A bash-only quote must not pass.
            completed = subprocess.run(
                ["/bin/sh", "-c", "v=" + quoted + '\nprintf %s "$v"\n'],
                capture_output=True,
            )
            got = completed.stdout.decode("utf-8")
            if completed.returncode != 0:
                problem = f"sh {completed.returncode} {completed.stderr.decode('utf-8', 'replace')}"
            elif got != expected:
                problem = "roundtrip mismatch"
        self.check("french models line roundtrips", problem)
        newline = self.base / "newline-catalog.txt"
        newline.write_bytes(b"installed=one\ntwo\n")
        rejected = False
        try:
            embed.parse_catalog(newline)
        except SystemExit:
            rejected = True
        self.check("generator rejects a broken catalog line", None if rejected else "accepted")
        self.injection()

    def injection(self):
        src = self.script.read_text(encoding="utf-8")
        runtime = src.split("# BEGIN bootstrap runtime\n", 1)[1].split("# END bootstrap runtime\n", 1)[0]
        import embed

        nasty = "'$(exit 9) \" $ ` \\ % &"
        lookup = "\n".join(
            [
                "bootstrap_lookup() {",
                "\t_bs_lookup=",
                '\tcase "$1:$2" in',
                "\tte:nasty)",
                f"\t\t_bs_lookup={embed.sh_quote(nasty)}",
                "\t\t;;",
                "\ten-US:nasty)",
                f"\t\t_bs_lookup={embed.sh_quote(nasty)}",
                "\t\t;;",
                "\tte:order)",
                "\t\t_bs_lookup='{2}|{1}|{1}'",
                "\t\t;;",
                "\ten-US:order)",
                "\t\t_bs_lookup='{2}|{1}|{1}'",
                "\t\t;;",
                "\tte:drift)",
                "\t\t_bs_lookup='te no slot'",
                "\t\t;;",
                "\ten-US:drift)",
                "\t\t_bs_lookup='en {1}'",
                "\t\t;;",
                "\tte:next)",
                "\t\t_bs_lookup='te next'",
                "\t\t;;",
                "\ten-US:next)",
                "\t\t_bs_lookup='en next'",
                "\t\t;;",
                "\tte:slot)",
                "\t\t_bs_lookup='{1}-{2}'",
                "\t\t;;",
                "\ten-US:slot)",
                "\t\t_bs_lookup='{1}-{2}'",
                "\t\t;;",
                "\t*) return 1 ;;",
                "\tesac",
                "}",
            ]
        )
        script = self.fresh("inject") / "inject.sh"
        script.write_text(
            "#!/bin/sh\nset -eu\n"
            + runtime
            + lookup
            + "\nBOOTSTRAP_LANG=te\n"
            + "bootstrap_text nasty\n"
            + "printf '\\n'\n"
            + "bootstrap_text order A B\n"
            + "printf '\\n'\n"
            + "bootstrap_text drift SLOT\n"
            + "printf '\\n'\n"
            + "bootstrap_text next\n"
            + "printf '\\n'\n"
            + "bootstrap_text slot 'pre{2}post' Z\n"
            + "printf '\\n'\n",
            encoding="utf-8",
        )
        os.chmod(script, 0o755)
        completed = subprocess.run([self.tools["sh"], str(script)], capture_output=True, text=True)
        lines = completed.stdout.splitlines()
        problem = None
        if completed.returncode != 0:
            problem = f"exit {completed.returncode} {completed.stderr}"
        elif lines != [nasty, "B|A|A", "en SLOT", "te next", "pre{2}post-Z"]:
            problem = repr(lines)
        self.check("catalog rendering stays data", problem)

    def want(self, name, code, text, tag, checks):
        problems = []
        for kind, msg_id, args in checks:
            if kind == "has":
                found = self.has_sentence(text, tag, msg_id, args)
            elif kind == "refuse":
                found = self.has_refuse(text, tag, msg_id, args)
            elif kind == "lack":
                for locale in (tag, "en-US"):
                    sentence = self.sentence(locale, msg_id, args)
                    if sentence and sentence in text:
                        found = f"{locale} {msg_id} present"
                        break
                else:
                    found = None
            else:
                found = f"bad check {kind}"
            if found:
                problems.append(found)
        self.check(name, "; ".join(problems) or None)

    def success_install(self, name, tag, extra_argv, extra_env, checks, mode="both", archive=None):
        prefix = self.fresh("pfx")
        home = self.fresh("home")
        env = self.env(HOME=str(home), SOLSTONE_INSTALL_LANG=tag, **extra_env)
        if archive is None:
            code, text = self.run(self.install_argv(prefix, extra_argv), env, mode)
        else:
            code, text = self.signed_env_install(prefix, *archive, extra_argv, env, mode)
        if code != 0:
            self.fail(name, f"exit {code}: {text[-300:]}")
            return code, text, prefix, home
        self.want(name, code, text, tag, checks)
        return code, text, prefix, home

    def cases(self):
        self.language_selection()
        self.root_locale_probes()
        self.setup_locale_handoff()
        self.success_matrix()
        self.refusals()
        self.prune_and_setup()
        self.oracle()

    def _probe_records(self, text):
        records = []
        for chunk in text.split("\n#END\n"):
            body = chunk.strip("\n")
            if not body.strip():
                continue
            lines = body.split("\n")
            env = {}
            for line in lines[1:]:
                if "=" not in line:
                    continue
                key, value = line.split("=", 1)
                env[key] = value
            records.append((lines[0], env))
        return records

    def _command_records(self, text):
        records = []
        for label, env in self._probe_records(text):
            if label.startswith("cmd "):
                records.append((label[4:].split(" "), env))
        return records

    def _recording_bin(self, path, log, label, follow):
        write_exe(
            path,
            "#!/bin/sh\n"
            "{\n"
            f"printf '%s\\n' '{label}'\n"
            "env\n"
            "printf '\\n#END\\n'\n"
            f'}} >> "{log}"\n'
            f"{follow}",
        )

    def _trusted_script(self, trusted):
        copied = self.fresh("root-copy") / "install.sh"
        text = Path(self.bootstrap).read_text(encoding="utf-8")
        needle = 'TRUSTED_ROOT_PATH="/usr/sbin:/usr/bin:/sbin:/bin"'
        if text.count(needle) != 1:
            return None
        copied.write_text(
            text.replace(needle, f'TRUSTED_ROOT_PATH="{trusted}"', 1),
            encoding="utf-8",
        )
        os.chmod(copied, 0o755)
        return copied

    def _refuse_problem(self, code, text, tag):
        problem = None if code == 2 else f"exit {code}"
        if code != 2:
            return problem
        problem = self.has_refuse(text, tag, "unknown-argument", ["--not-a-flag"])
        other = "te" if tag == "en-US" else "en-US"
        other_sentence = self.sentence(other, "unknown-argument", ["--not-a-flag"])
        if other_sentence in text:
            problem = (problem or "") + f" also {other}"
        return problem

    def encoding_fallback(self, home, base_argv, bare):
        outside = self.fresh("outside-locale")
        outside_log = outside / "ran"
        write_exe(
            outside / "locale",
            "#!/bin/sh\n"
            f"printf 'ran\\n' >> \"{outside_log}\"\n"
            "printf '%s\\n' 'UTF-8'\n",
        )

        def absent(name, extra, tag):
            if outside_log.exists():
                outside_log.unlink()
            env = self.env(
                HOME=str(home),
                SOLSTONE_INSTALL_LANG="te",
                PATH=str(bare),
                **extra,
            )
            code, text = self.run(base_argv, env, "both")
            problem = self._refuse_problem(code, text, tag)
            if outside_log.exists():
                problem = (problem or "") + " outside locale ran"
            self.check(
                name,
                None if code == 2 and not problem else f"exit {code} {problem} {text[-120:]}",
            )

        absent(
            "absent locale prefers LC_ALL over LANG",
            {"LC_ALL": "C", "LANG": "en_US.UTF-8"},
            "en-US",
        )
        absent(
            "absent locale prefers LC_CTYPE over LANG",
            {"LC_ALL": None, "LC_CTYPE": "C", "LANG": "en_US.UTF-8"},
            "en-US",
        )
        absent(
            "absent locale uses LANG",
            {"LC_ALL": None, "LC_CTYPE": None, "LANG": "en_US.UTF-8"},
            "te",
        )
        absent(
            "absent locale prefers LC_CTYPE over a non-UTF-8 LANG",
            {"LC_ALL": None, "LC_CTYPE": "en_US.UTF-8", "LANG": "C"},
            "te",
        )
        absent(
            "absent locale treats an empty value as unset",
            {"LC_ALL": "", "LC_CTYPE": "", "LANG": "en_US.UTF-8"},
            "te",
        )
        absent(
            "absent locale ignores LC_MESSAGES and LANGUAGE",
            {
                "LC_ALL": "C",
                "LC_MESSAGES": "en_US.UTF-8",
                "LANGUAGE": "en_US.UTF-8",
            },
            "en-US",
        )
        for name, body in (
            ("empty locale charmap stays English", "#!/bin/sh\nexit 0\n"),
            ("failing empty locale charmap stays English", "#!/bin/sh\nexit 1\n"),
        ):
            directory = self.fresh("charmap")
            write_exe(directory / "locale", body)
            env = self.env(
                HOME=str(home),
                SOLSTONE_INSTALL_LANG="te",
                LC_ALL="C.UTF-8",
                PATH=str(directory),
            )
            code, text = self.run(base_argv, env, "both")
            problem = self._refuse_problem(code, text, "en-US")
            self.check(
                name,
                None if code == 2 and not problem else f"exit {code} {problem} {text[-120:]}",
            )

    def nonroot_locale_probe(self, home, base_argv):
        shim = self.fresh("locale-record")
        log = shim / "locale.log"
        self._recording_bin(shim / "locale", log, "locale", "printf '%s\\n' 'UTF-8'\n")
        env = self.env(
            HOME=str(home),
            SOLSTONE_INSTALL_LANG="te",
            PATH=str(shim) + ":" + os.environ["PATH"],
        )
        code, text = self.run(base_argv, env, "both")
        raw = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
        problem = self._refuse_problem(code, text, "te")
        if not raw.strip():
            problem = (problem or "") + " locale record missing"
        elif "SOLSTONE_INSTALL_LANG=" in raw:
            problem = (problem or "") + " language variable"
        self.check(
            "non-root locale probe does not see the language variable",
            None if code == 2 and not problem else f"exit {code} {problem}",
        )

    def root_locale_probes(self):
        self.root_unknown_argument()
        self.root_exports_path()

    def root_unknown_argument(self):
        trusted = self.fresh("trusted")
        caller = self.fresh("caller")
        log_dir = self.fresh("logs")
        log = log_dir / "trusted.log"
        caller_log = log_dir / "caller.log"
        os.symlink(which("env"), trusted / "env")
        self._recording_bin(trusted / "id", log, "id", "printf '%s\\n' 0\n")
        self._recording_bin(
            trusted / "locale",
            log,
            "locale",
            "printf '%s\\n' 'ANSI_X3.4-1968'\n",
        )
        self._recording_bin(
            caller / "locale",
            caller_log,
            "caller-locale",
            "printf '%s\\n' 'UTF-8'\n",
        )
        script = self._trusted_script(trusted)
        if script is None:
            self.fail("root probe does not see the language variable", "trusted path assignment missing")
            return
        caller_env = self.env(
            HOME=str(self.fresh("home")),
            SOLSTONE_INSTALL_LANG="te",
            LC_ALL="C.UTF-8",
            PATH=str(caller),
        )
        code, text = self.run(
            [str(script), "--prefix", str(self.fresh("pfx")), "--not-a-flag"],
            caller_env,
        )
        raw = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
        records = self._probe_records(raw)
        id_records = [env for label, env in records if label == "id"]
        locale_records = [env for label, env in records if label == "locale"]
        problem = self._refuse_problem(code, text, "en-US")
        if caller_log.exists():
            problem = (problem or "") + " caller locale ran"
        if len(id_records) != 1 or len(locale_records) != 1:
            problem = (problem or "") + f" records id={len(id_records)} locale={len(locale_records)}"
        if "SOLSTONE_INSTALL_LANG=" in raw:
            problem = (problem or "") + " language variable"
        for label, env in records:
            extra = sorted(key for key in env if key not in caller_env and key != "_")
            if extra:
                shown = ",".join(f"{key}={env[key]}" for key in extra)
                problem = (problem or "") + f" {label} extra keys {shown}"
        self.check("root probe does not see the language variable", problem or None)

    def root_exports_path(self):
        trusted = self.fresh("trusted")
        caller = self.fresh("caller")
        log_dir = self.fresh("logs")
        log = log_dir / "uname.log"
        caller_log = log_dir / "caller-uname.log"
        os.symlink(which("env"), trusted / "env")
        os.symlink(which("tr"), trusted / "tr")
        self._recording_bin(trusted / "id", log, "id", "printf '%s\\n' 0\n")
        self._recording_bin(trusted / "locale", log, "locale", "printf '%s\\n' 'POSIX'\n")
        self._recording_bin(
            trusted / "uname",
            log,
            "uname",
            "if [ \"${1:-}\" = \"-s\" ]; then\n"
            "printf '%s\\n' Darwin\n"
            "else\n"
            "printf '%s\\n' x86_64\n"
            "fi\n",
        )
        write_exe(
            caller / "uname",
            "#!/bin/sh\n"
            f"printf 'ran\\n' >> \"{caller_log}\"\n"
            "printf '%s\\n' Linux\n",
        )
        script = self._trusted_script(trusted)
        if script is None:
            self.fail("root install exports the trusted PATH before uname", "trusted path assignment missing")
            return
        caller_env = self.env(
            HOME=str(self.fresh("home")),
            SOLSTONE_INSTALL_LANG="te",
            LC_ALL="C.UTF-8",
            PATH=None,
        )
        caller_env.pop("SOLSTONE_UNAME_S", None)
        caller_env.pop("SOLSTONE_UNAME_M", None)
        code, text = self.run([str(script), "--prefix", str(self.fresh("pfx"))], caller_env)
        raw = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
        uname_envs = [env for label, env in self._probe_records(raw) if label == "uname"]
        problem = None if code == 2 else f"exit {code} {text[-160:]}"
        if code == 2:
            problem = self.has_refuse(text, "en-US", "macos-app", [])
            if self.sentence("te", "macos-app", []) in text:
                problem = (problem or "") + " telugu"
        if caller_log.exists():
            problem = (problem or "") + " caller uname ran"
        if not uname_envs:
            problem = (problem or "") + " trusted uname did not run"
        elif any(env.get("PATH") != str(trusted) for env in uname_envs):
            problem = (problem or "") + " PATH " + ",".join(env.get("PATH", "") for env in uname_envs)
        self.check("root install exports the trusted PATH before uname", problem or None)

    def _spy_install(self, extra_argv, extra_env):
        spy = self.fresh("spy") / "env"
        archive = self.build_archive("1.0.22", "exit 0\n", spy=str(spy))
        prefix = self.fresh("pfx")
        home = self.fresh("home")
        code, text = self.signed_env_install(
            prefix,
            *archive,
            extra_argv,
            self.env(HOME=str(home), **extra_env),
        )
        raw = spy.read_text(encoding="utf-8", errors="replace") if spy.exists() else ""
        return code, text, self._command_records(raw), prefix, home

    def _tree_has_locale(self, root):
        needle = b"SOLSTONE_LOCALE"
        if not root.exists():
            return None
        for dirpath, _, files in os.walk(root):
            for name in files:
                path = Path(dirpath) / name
                try:
                    data = path.read_bytes()
                except OSError:
                    continue
                if needle in data:
                    return str(path)
        return None

    def setup_locale_handoff(self):
        code, text, records, prefix, home = self._spy_install(
            ["--no-path"],
            {
                "SOLSTONE_INSTALL_LANG": "te",
                "DISPLAY": ":99",
                "SOLSTONE_OPEN_EXIT": "0",
            },
        )
        groups = {"setup": [], "version": [], "settings": [], "open": []}
        for argv, env in records:
            if "setup" in argv:
                groups["setup"].append(env)
            elif "--version" in argv:
                groups["version"].append(env)
            elif "settings" in argv:
                groups["settings"].append(env)
            elif "open" in argv:
                groups["open"].append(env)
        problem = None if code == 0 else f"exit {code} {text[-200:]}"
        if code == 0:
            problem = self.has_sentence(
                text, "te", "installed", ["solstone-journal", "1.0.22", str(prefix)]
            )
        for kind in groups:
            if not groups[kind]:
                problem = (problem or "") + f" missing {kind}"
        for env in groups["setup"]:
            if env.get("SOLSTONE_LOCALE") != "te":
                problem = (problem or "") + " setup locale"
            if "SOLSTONE_INSTALL_LANG" in env or "BOOTSTRAP_LANG" in env:
                problem = (problem or "") + " setup saw the installer variable"
        for kind in ("version", "settings", "open"):
            for env in groups[kind]:
                if "SOLSTONE_LOCALE" in env or "SOLSTONE_INSTALL_LANG" in env:
                    problem = (problem or "") + f" {kind} saw a language variable"
        saved = self._tree_has_locale(prefix) or self._tree_has_locale(home)
        if saved:
            problem = (problem or "") + f" persisted {saved}"
        self.check("setup receives the resolved language only", problem or None)

        code, text, records, prefix, _home = self._spy_install(
            ["--no-path", "--no-start"],
            {},
        )
        setups = [env for argv, env in records if "setup" in argv]
        problem = None if code == 0 else f"exit {code} {text[-160:]}"
        if code == 0 and "PATH not updated (--no-path)" not in text:
            problem = (problem or "") + " english line missing"
        if not setups:
            problem = (problem or "") + " setup missing"
        elif any("SOLSTONE_LOCALE" in env for env in setups):
            problem = (problem or "") + " setup received a language"
        self.check("setup omits the language when the caller did not choose one", problem or None)

        code, text, records, _prefix, _home = self._spy_install(
            ["--no-path", "--no-start"],
            {"SOLSTONE_INSTALL_LANG": "te", "LC_ALL": "C"},
        )
        setups = [env for argv, env in records if "setup" in argv]
        problem = None if code == 0 else f"exit {code} {text[-160:]}"
        if code == 0 and "PATH not updated (--no-path)" not in text:
            problem = (problem or "") + " english line missing"
        telugu = self.sentence("te", "path-not-updated", [])
        if telugu in text:
            problem = (problem or "") + " telugu"
        if not setups:
            problem = (problem or "") + " setup missing"
        elif any(env.get("SOLSTONE_LOCALE") for env in setups):
            problem = (problem or "") + " setup received a language"
        self.check("setup omits the language when the choice fell back to English", problem or None)

        code, text, records, _prefix, _home = self._spy_install(
            ["--role", "cli", "--no-path", "--no-start"],
            {"SOLSTONE_INSTALL_LANG": "te"},
        )
        problem = None if code == 0 else f"exit {code} {text[-160:]}"
        versions = [env for argv, env in records if "--version" in argv]
        if not versions:
            problem = (problem or "") + " version missing"
        if any("SOLSTONE_LOCALE" in env or "SOLSTONE_INSTALL_LANG" in env for _argv, env in records):
            problem = (problem or "") + " probe saw a language variable"
        self.check("version probes do not receive the installer language", problem or None)

        code, _text, records, _prefix, _home = self._spy_install(
            ["--no-path", "--no-start"],
            {"SOLSTONE_INSTALL_LANG": "en-US"},
        )
        setups = [env for argv, env in records if "setup" in argv]
        versions = [env for argv, env in records if "--version" in argv]
        problem = None if code == 0 else f"exit {code}"
        if not setups:
            problem = (problem or "") + " setup missing"
        elif any(env.get("SOLSTONE_LOCALE") != "en-US" for env in setups):
            problem = (problem or "") + " setup locale"
        if any("SOLSTONE_LOCALE" in env for env in versions):
            problem = (problem or "") + " version saw the language"
        self.check("setup receives an explicit English choice", problem or None)

        for tag in ("pt-BR", "id", "ja", "ko", "mr", "vi"):
            code, text, records, _prefix, _home = self._spy_install(
                ["--no-path", "--no-start"],
                {"SOLSTONE_INSTALL_LANG": tag},
            )
            setups = [env for argv, env in records if "setup" in argv]
            problem = None if code == 0 else f"exit {code} {text[-160:]}"
            if code == 0:
                problem = self.has_sentence(text, tag, "path-not-updated", [])
            if not setups:
                problem = (problem or "") + " setup missing"
            elif any(env.get("SOLSTONE_LOCALE") != tag for env in setups):
                problem = (problem or "") + " setup locale"
            self.check(f"setup and this script both speak {tag}", problem or None)


    def language_selection(self):
        prefix = self.fresh("tag")
        home = self.fresh("home")
        base_argv = [self.bootstrap, "--prefix", str(prefix), "--not-a-flag"]
        cases = [
            ("empty tag", {"SOLSTONE_INSTALL_LANG": ""}, "en-US"),
            ("tag TE", {"SOLSTONE_INSTALL_LANG": "TE"}, "en-US"),
            ("tag es", {"SOLSTONE_INSTALL_LANG": "es"}, "en-US"),
            ("tag es-1996", {"SOLSTONE_INSTALL_LANG": "es-1996"}, "en-US"),
            ("tag zh-TW", {"SOLSTONE_INSTALL_LANG": "zh-TW"}, "en-US"),
            ("tag pt", {"SOLSTONE_INSTALL_LANG": "pt"}, "en-US"),
            ("tag te on a pipe", {"SOLSTONE_INSTALL_LANG": "te"}, "en-US"),
        ]
        for name, extra, tag in cases:
            mode = "stdin_pipe" if name.endswith("pipe") else "both"
            # A pipe case still has stderr on the pty, so te is selected.
            # The "pipe does not force English" case is a success install below.
            if name.endswith("pipe"):
                tag = "te"
            env = self.env(HOME=str(home), **extra)
            if name.endswith("pipe"):
                mode = "both"
                # stdout and stderr are not a tty: duplicate onto a pipe by
                # using stderr_file, which is English.
                mode = "stderr_file"
            code, text = self.run(base_argv, env, mode if name.endswith("pipe") else "both")
            if name.endswith("pipe"):
                problem = self.has_refuse(text, "en-US", "unknown-argument", ["--not-a-flag"])
                self.check("te with redirected stderr stays English", None if code == 2 and not problem else f"exit {code} {problem} {text[-200:]}")
                continue
            problem = self.has_refuse(text, tag, "unknown-argument", ["--not-a-flag"])
            self.check(name, None if code == 2 and not problem else f"exit {code} {problem}")

        for tag in LOCALES:
            if tag == "en-US":
                continue
            env = self.env(HOME=str(home), SOLSTONE_INSTALL_LANG=tag)
            code, text = self.run(base_argv, env, "both")
            problem = self.has_refuse(text, tag, "unknown-argument", ["--not-a-flag"])
            self.check(f"refusal in {tag}", None if code == 2 and not problem else f"exit {code} {problem} {text[-180:]}")

        env = self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te", LC_ALL="C")
        code, text = self.run(base_argv, env, "both")
        problem = self.has_refuse(text, "en-US", "unknown-argument", ["--not-a-flag"])
        telugu = self.sentence("te", "unknown-argument", ["--not-a-flag"])
        if telugu in text:
            problem = (problem or "") + " telugu on LC_ALL=C"
        self.check("LC_ALL=C stays English", None if code == 2 and not problem else f"exit {code} {problem}")

        shim = self.fresh("locale-shim")
        write_exe(shim / "locale", "#!/bin/sh\nprintf '%s\\n' 'UTF-8'\n")
        env = self.env(
            HOME=str(home),
            SOLSTONE_INSTALL_LANG="te",
            LC_ALL="de_DE.UTF-8",
            PATH=str(shim) + ":" + os.environ["PATH"],
        )
        code, text = self.run(base_argv, env, "both")
        problem = self.has_refuse(text, "te", "unknown-argument", ["--not-a-flag"])
        self.check(
            "tag te ignores the locale name",
            None if code == 2 and not problem else f"exit {code} {problem}",
        )
        env = self.env(
            HOME=str(home),
            LC_ALL="de_DE.UTF-8",
            PATH=str(shim) + ":" + os.environ["PATH"],
        )
        code, text = self.run(base_argv, env, "both")
        problem = self.has_refuse(text, "en-US", "unknown-argument", ["--not-a-flag"])
        if self.sentence("te", "unknown-argument", ["--not-a-flag"]) in text:
            problem = "telugu without the tag"
        self.check(
            "unset tag ignores LC_ALL",
            None if code == 2 and not problem else f"exit {code} {problem}",
        )

        bare = self.fresh("no-locale")
        for directory in ("/bin", "/usr/bin", "/sbin", "/usr/sbin"):
            if not os.path.isdir(directory):
                continue
            for name in os.listdir(directory):
                if name == "locale":
                    continue
                source = os.path.join(directory, name)
                target = bare / name
                # lexists: a dangling symlink is already there, and exists() would miss it.
                if os.path.lexists(target) or os.path.isdir(source):
                    continue
                os.symlink(source, target)
        env = self.env(
            HOME=str(home),
            SOLSTONE_INSTALL_LANG="te",
            LC_ALL="C.UTF-8",
            PATH=str(bare),
        )
        code, text = self.run(base_argv, env, "both")
        problem = self.has_refuse(text, "te", "unknown-argument", ["--not-a-flag"])
        self.check(
            "absent locale with C.UTF-8 selects te",
            None if code == 2 and not problem else f"exit {code} {problem} {text[-160:]}",
        )
        env = self.env(
            HOME=str(home),
            SOLSTONE_INSTALL_LANG="te",
            LC_ALL="C",
            PATH=str(bare),
        )
        code, text = self.run(base_argv, env, "both")
        problem = self.has_refuse(text, "en-US", "unknown-argument", ["--not-a-flag"])
        self.check(
            "absent locale with LC_ALL=C stays English",
            None if code == 2 and not problem else f"exit {code} {problem}",
        )
        self.encoding_fallback(home, base_argv, bare)
        self.nonroot_locale_probe(home, base_argv)
        env = self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te")
        code, text = self.run([self.bootstrap, "--prefix"], env, "both")
        english = "--prefix requires a value"
        self.check(
            "flag without a value stays English",
            None if code == 2 and english in text else f"exit {code} {text[-160:]}",
        )

    def success_matrix(self):
        installed = ("has", "installed", ["solstone-journal", "1.0.22", None])
        # prefix is filled per run inside the helper below
        common_tail = [("has", "then-version", ["journal"])]
        for tag in LOCALES:
            prefix_holder = {}

            def checks_for(prefix, holder=prefix_holder):
                holder["prefix"] = prefix
                return [
                    ("has", "installed", ["solstone-journal", "1.0.22", str(prefix)]),
                    ("has", "path-not-updated", []),
                    ("has", "then-version", ["journal"]),
                    ("lack", "finish-command", []),
                    ("lack", "finish-browser", []),
                ]

            prefix = self.fresh("pfx")
            home = self.fresh("home")
            env = self.env(HOME=str(home), SOLSTONE_INSTALL_LANG=tag)
            code, text = self.run(
                self.install_argv(prefix, ["--no-path", "--no-start"]),
                env,
            )
            problems = []
            if code != 0:
                problems.append(f"exit {code} {text[-200:]}")
            else:
                for kind, msg_id, args in checks_for(prefix):
                    if kind == "has":
                        found = self.has_sentence(text, tag, msg_id, args)
                    else:
                        found = None
                        for locale in (tag, "en-US"):
                            sentence = self.sentence(locale, msg_id, args)
                            if sentence in text:
                                found = f"{msg_id} leaked"
                    if found:
                        problems.append(found)
                if "lane=release" not in text or "current -> " not in text:
                    problems.append("machine tokens")
            self.check(f"success in {tag}", "; ".join(problems) or None)

        # Telugu handoff and profile branches.
        prefix = self.fresh("pfx")
        home = self.fresh("home")
        env = self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te")
        code, text = self.run(self.install_argv(prefix, ["--no-path"]), env, "stdin_pipe")
        problems = []
        if code != 0:
            problems.append(f"exit {code}")
        problems.append(self.has_sentence(text, "te", "installed", ["solstone-journal", "1.0.22", str(prefix)]) or "")
        problems.append(self.has_sentence(text, "te", "path-not-updated", []) or "")
        for msg_id in ("use-terminal-file", "use-terminal-profile", "new-terminals"):
            sentence = self.sentence("te", msg_id, [str(home / ".profile")] if msg_id == "use-terminal-file" else [])
            english = self.sentence("en-US", msg_id, [str(home / ".profile")] if msg_id == "use-terminal-file" else [])
            if sentence in text or (english != sentence and english in text):
                problems.append(f"{msg_id} on --no-path")
        self.check("piped stdin still speaks Telugu", "; ".join(p for p in problems if p) or None)

        code, text = self.run(
            self.install_argv(self.fresh("pfx"), ["--no-path", "--no-start"]),
            self.env(HOME=str(self.fresh("home")), SOLSTONE_INSTALL_LANG="te"),
            "stderr_file",
        )
        english = self.sentence("en-US", "installed", ["solstone-journal", "1.0.22", ""])
        # prefix differs; compare the stable prefix of the sentence.
        head = self.sentence("en-US", "path-not-updated", [])
        telugu = self.sentence("te", "path-not-updated", [])
        self.check(
            "redirected stderr success stays English",
            None if code == 0 and head in text and telugu not in text else f"exit {code} {text[-200:]}",
        )
        code, text = self.run(
            self.install_argv(self.fresh("pfx"), ["--no-path", "--no-start"]),
            self.env(HOME=str(self.fresh("home")), SOLSTONE_INSTALL_LANG="te"),
            "stdout_file",
        )
        self.check(
            "redirected stdout stays English while stderr is a terminal",
            None if code == 0 and head in text and telugu not in text else f"exit {code} {text[-200:]}",
        )
        code, text = self.run(
            self.install_argv(self.fresh("pfx"), ["--no-path", "--no-start"]),
            self.env(HOME=str(self.fresh("home")), SOLSTONE_INSTALL_LANG="te"),
            "joined_stderr",
        )
        joined = self.has_sentence(text, "te", "path-not-updated", [])
        self.check(
            "stdout joined to stderr speaks Telugu",
            None if code == 0 and not joined else f"exit {code} {joined} {text[-200:]}",
        )
        parent_args = [
            "--no-path",
            "--no-start",
            "--role",
            "journal",
            "--lane",
            "release",
            "--version",
            "1.0.22",
            "--origin",
            "https://updates.solstone.app",
        ]
        for name, extra, tag in (
            ("handoff branch speaks Telugu", {"SOLSTONE_INSTALL_LANG": "te", "SOLSTONE_INSTALLER_NO_HANDOFF": "1"}, "te"),
            ("direct branch speaks Telugu", {"SOLSTONE_INSTALL_LANG": "te"}, "te"),
            ("parent shape without a tag stays English", {}, "en-US"),
        ):
            prefix = self.fresh("pfx")
            code, text = self.run(
                self.install_argv(prefix, parent_args),
                self.env(HOME=str(self.fresh("home")), **extra),
                "joined_stderr",
            )
            problem = self.has_sentence(text, tag, "installed", ["solstone-journal", "1.0.22", str(prefix)])
            if tag == "en-US" and telugu in text:
                problem = (problem or "") + " telugu leaked"
            self.check(name, None if code == 0 and not problem else f"exit {code} {problem} {text[-200:]}")

        profile = self.fresh("profile") / "rc"
        prefix = self.fresh("pfx")
        home = self.fresh("home")
        code, text = self.run(
            self.install_argv(prefix, ["--no-start"]),
            self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te", SOLSTONE_PROFILE=str(profile)),
        )
        self.want(
            "profile file",
            code,
            text,
            "te",
            [
                ("has", "installed", ["solstone-journal", "1.0.22", str(prefix)]),
                ("has", "path-updated", [str(profile)]),
                ("has", "use-terminal-file", [str(profile)]),
                ("has", "then-version", ["journal"]),
            ]
            if code == 0
            else [],
        )
        if code != 0:
            self.fail("profile file exit", f"exit {code} {text[-200:]}")

        prefix = self.fresh("pfx")
        home = self.fresh("home")
        code, text = self.run(
            self.install_argv(prefix, ["--no-start"]),
            self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te"),
        )
        self.want(
            "journal profile",
            code,
            text,
            "te",
            [
                ("has", "path-updated", ["~/.profile"]),
                ("has", "new-terminals", []),
                ("has", "installed", ["solstone-journal", "1.0.22", str(prefix)]),
            ]
            if code == 0
            else [],
        )
        if code != 0:
            self.fail("journal profile", f"exit {code} {text[-200:]}")

        prefix = self.fresh("pfx")
        home = self.fresh("home")
        code, text = self.run(
            self.install_argv(prefix, ["--role", "cli"]),
            self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te"),
        )
        problem = None if code == 0 else f"exit {code} {text[-200:]}"
        if code == 0:
            problem = self.has_sentence(text, "te", "use-terminal-profile", [])
            extra = self.has_sentence(text, "te", "installed", ["solstone-journal", "1.0.22", str(prefix)])
            problem = "; ".join(p for p in (problem, extra) if p) or None
        self.check("cli profile", problem)

        self.handoff("browser opened", {"DISPLAY": ":99", "SOLSTONE_OPEN_EXIT": "0"}, ["finish-browser", "after-setup-gui"])
        self.handoff(
            "browser failed",
            {"DISPLAY": ":99", "SOLSTONE_OPEN_EXIT": "1"},
            ["finish-command", "browser-failed", "after-setup-gui"],
        )
        self.handoff(
            "headless handoff",
            {"DISPLAY": "", "WAYLAND_DISPLAY": ""},
            ["finish-command", "forward-ports", "replace-login", "print-url-init", "after-setup-headless"],
            ssh=True,
        )

        prefix = self.fresh("pfx")
        home = self.fresh("home")
        code, text = self.run(
            self.install_argv(prefix, ["--no-path"]),
            self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te", SOLSTONE_INSTALLER_NO_HANDOFF="1", DISPLAY=":99"),
        )
        problem = None if code == 0 else f"exit {code}"
        if code == 0:
            problem = self.has_sentence(text, "te", "installed", ["solstone-journal", "1.0.22", str(prefix)])
            for msg_id in ("finish-browser", "finish-command"):
                if self.sentence("te", msg_id, []) in text or self.sentence("en-US", msg_id, []) in text:
                    problem = (problem or "") + f" {msg_id}"
        self.check("delegated handoff omits finish lines", problem or None)

        spy = self.fresh("spy") / "env"
        archive = self.build_archive("1.0.22", "exit 0\n", spy=str(spy))
        prefix = self.fresh("pfx")
        home = self.fresh("home")
        code, text = self.signed_env_install(
            prefix,
            *archive,
            ["--no-path", "--no-start"],
            self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te"),
        )
        problem = None if code == 0 else f"exit {code} {text[-200:]}"
        if code == 0:
            logged = spy.read_text(encoding="utf-8", errors="replace") if spy.exists() else ""
            if not logged.strip():
                problem = "spy missing"
            elif "SOLSTONE_INSTALL_LANG=" in logged or "BOOTSTRAP_LANG=" in logged:
                problem = "child saw the language variable"
            else:
                problem = self.has_sentence(text, "te", "installed", ["solstone-journal", "1.0.22", str(prefix)])
        self.check("child processes do not see the language variable", problem)

    def handoff(self, name, extra_env, ids, ssh=False):
        prefix = self.fresh("pfx")
        home = self.fresh("home")
        env = self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te", **extra_env)
        code, text = self.run(self.install_argv(prefix, ["--no-path"]), env)
        checks = [("has", "installed", ["solstone-journal", "1.0.22", str(prefix)]), ("has", "next-app", []), ("has", "linux-app", [])]
        checks.extend(("has", msg_id, []) for msg_id in ids)
        if code != 0:
            self.fail(name, f"exit {code} {text[-250:]}")
            return
        self.want(name, code, text, "te", checks)
        if ssh:
            ssh_line = "  ssh -N -L 6123:127.0.0.1:6123 -L 7659:127.0.0.1:7659 YOUR_LOGIN@JOURNAL_COMPUTER"
            self.check(name + " ssh line", None if ssh_line in text else "ssh line changed")

    def floor_env(self, **extra):
        cleaned = {key: value for key, value in extra.items() if value is not None}
        env = self.env(SOLSTONE_UNAME_S="Linux", SOLSTONE_UNAME_M="x86_64", **cleaned)
        defaults = {
            "SOLSTONE_LIBC_VERSION": "2.34",
            "SOLSTONE_LIBSTDCXX_GLIBCXX": "GLIBCXX_3.4.29",
            "SOLSTONE_LIBGOMP": "present",
            "SOLSTONE_LIBGCC_S": "present",
            "SOLSTONE_LIBZ": "present",
        }
        for key, default in defaults.items():
            if key in extra and extra[key] is None:
                env.pop(key, None)
            elif key not in extra:
                env[key] = default
        return env

    def refuse_run(self, name, argv, env, msg_id, args, exit_code=2, upgrade=False):
        code, text = self.run(argv, env, "both")
        problem = None if code == exit_code else f"exit {code} {text[-220:]}"
        if code == exit_code:
            problem = self.has_refuse(text, "te", msg_id, args)
            floor = self.sentence("te", "floor-still-running", [])
            english_floor = self.sentence("en-US", "floor-still-running", [])
            if upgrade:
                if floor not in text:
                    problem = (problem or "") + " missing floor sentence"
            elif floor in text or (english_floor != floor and english_floor in text):
                problem = (problem or "") + " unexpected floor sentence"
        self.check(name, problem or None)
        return text

    def refusals(self):
        home = str(self.fresh("home"))
        te = self.env(HOME=home, SOLSTONE_INSTALL_LANG="te")
        prefix = self.fresh("file")
        (prefix / "notdir").write_text("x", encoding="utf-8")
        self.refuse_run(
            "prefix-not-dir",
            [self.bootstrap, "--prefix", str(prefix / "notdir")],
            te,
            "prefix-not-dir",
            [],
        )
        file_prefix = self.fresh("file") / "parent"
        file_prefix.write_text("x", encoding="utf-8")
        self.refuse_run(
            "prefix-unwritable",
            [self.bootstrap, "--prefix", str(file_prefix) + "/child"],
            te,
            "prefix-unwritable",
            [],
        )
        self.refuse_run(
            "home-unset",
            [self.bootstrap, "--prefix", str(self.fresh("pfx"))],
            self.env(HOME=None, SOLSTONE_INSTALL_LANG="te"),
            "home-unset",
            [],
        )
        self.refuse_run(
            "macos-app",
            [self.bootstrap, "--prefix", str(self.fresh("pfx"))],
            self.env(HOME=home, SOLSTONE_INSTALL_LANG="te", SOLSTONE_UNAME_S="Darwin"),
            "macos-app",
            [],
        )
        self.refuse_run(
            "os-name",
            [self.bootstrap, "--prefix", str(self.fresh("pfx"))],
            self.env(HOME=home, SOLSTONE_INSTALL_LANG="te", SOLSTONE_UNAME_S="FreeBSD"),
            "os-name",
            ["FreeBSD"],
        )
        self.refuse_run(
            "arch-name",
            [self.bootstrap, "--prefix", str(self.fresh("pfx"))],
            self.env(HOME=home, SOLSTONE_INSTALL_LANG="te", SOLSTONE_UNAME_S="Linux", SOLSTONE_UNAME_M="ppc64"),
            "arch-name",
            ["ppc64"],
        )
        empty = self.fresh("empty")
        self.refuse_run(
            "upgrade-missing",
            [self.bootstrap, "--prefix", str(empty), "--upgrade"],
            te,
            "upgrade-missing",
            [],
        )
        self.refuse_run(
            "standalone-retired",
            [self.bootstrap],
            self.env(HOME=str(self.fresh("home")), SOLSTONE_INSTALL_LANG="te"),
            "standalone-retired",
            ["journal"],
        )
        foreign = self.fresh("foreign")
        os.symlink("nowhere", foreign / "current")
        self.refuse_run(
            "not-ours",
            [self.bootstrap, "--prefix", str(foreign)],
            te,
            "not-ours",
            [str(foreign)],
        )
        for msg_id, libc, symbols, libs in (
            ("libc-undetermined", None, "GLIBCXX_3.4.29", "present"),
            ("glibc-too-old", "2.31", "GLIBCXX_3.4.29", "present"),
            ("cxx-missing", "2.34", "missing", "present"),
            ("cxx-too-old", "2.34", "GLIBCXX_3.4.28", "present"),
        ):
            extra = {
                "HOME": home,
                "SOLSTONE_INSTALL_LANG": "te",
                "SOLSTONE_LIBC_VERSION": libc,
                "SOLSTONE_LIBSTDCXX_GLIBCXX": symbols,
                "SOLSTONE_LIBGOMP": libs,
                "SOLSTONE_LIBGCC_S": libs,
                "SOLSTONE_LIBZ": libs,
            }
            env = self.floor_env(**extra)
            args = ["2.31"] if msg_id == "glibc-too-old" else []
            self.refuse_run(msg_id, [self.bootstrap, "--prefix", str(self.fresh("pfx"))], env, msg_id, args)
            env["UPGRADE_MARKER"] = "1"
            argv = [self.bootstrap, "--prefix", str(self.fresh("pfx")), "--upgrade"]
            self.refuse_run(msg_id + " upgrade", argv, env, msg_id, args, upgrade=True)
        for msg_id, key in (
            ("libgomp-missing", "SOLSTONE_LIBGOMP"),
            ("libgcc-missing", "SOLSTONE_LIBGCC_S"),
            ("libz-missing", "SOLSTONE_LIBZ"),
        ):
            env = self.floor_env(HOME=home, SOLSTONE_INSTALL_LANG="te")
            env[key] = "missing"
            self.refuse_run(msg_id, [self.bootstrap, "--prefix", str(self.fresh("pfx"))], env, msg_id, [])

        self.root_dot()
        self.route_locks()
        self.installed_tree_refusals()

    def root_dot(self):
        trusted = self.args.rlm_trusted
        if not trusted or not os.path.isdir(trusted):
            self.fail("prefix-dot-segments", "trusted root path missing")
            return
        copied = self.fresh("root-boot") / "install.sh"
        text = Path(self.bootstrap).read_text(encoding="utf-8")
        needle = 'TRUSTED_ROOT_PATH="/usr/sbin:/usr/bin:/sbin:/bin"'
        if needle not in text:
            self.fail("prefix-dot-segments", "trusted path assignment missing")
            return
        copied.write_text(text.replace(needle, f'TRUSTED_ROOT_PATH="{trusted}"', 1), encoding="utf-8")
        os.chmod(copied, 0o755)
        prefix = str(self.base / "dotseg" / ".." / "target")
        env = self.env(HOME=str(self.fresh("home")), SOLSTONE_INSTALL_LANG="te", RLM_FAKE_ROOT="1")
        self.refuse_run("prefix-dot-segments", [str(copied), "--prefix", prefix], env, "prefix-dot-segments", [])

    def route_locks(self):
        home = str(self.fresh("home"))
        te = self.env(HOME=home, SOLSTONE_INSTALL_LANG="te")

        def plant_stale(prefix, extra):
            lock = prefix / ".solstone-route.lock"
            lock.mkdir()
            (lock / "owner").write_text("solstone-route-lock-v1\n" + "ab" * 16 + "\n", encoding="utf-8")
            (lock / "pid").write_text("999999\n", encoding="utf-8")
            if extra:
                (lock / "extra").write_text("x", encoding="utf-8")
            return lock

        stale = self.fresh("stale")
        lock = plant_stale(stale, True)
        self.refuse_run(
            "lock-stale",
            [self.bootstrap, "--prefix", str(stale)],
            te,
            "lock-stale",
            [str(lock)],
        )
        held = self.fresh("held")
        os.symlink(str(self.fresh("held-target")), held / ".solstone-route.lock")
        self.refuse_run(
            "lock-held",
            [self.bootstrap, "--prefix", str(held)],
            te,
            "lock-held",
            [str(held / ".solstone-route.lock")],
        )
        acquired = self.fresh("acquired")
        plant_stale(acquired, False)
        bindir = self.fresh("mkdir-bin")
        count = bindir / "count"
        count.write_text("0", encoding="utf-8")
        write_exe(
            bindir / "mkdir",
            "#!/bin/sh\n"
            f'REAL="{self.tools["mkdir"]}"\n'
            'for arg in "$@"; do\n'
            '\t[ "$arg" = "-p" ] && exec "$REAL" "$@"\n'
            "done\n"
            f'n=$(cat "{count}")\n'
            f'printf %s\\n "$((n + 1))" > "{count}"\n'
            '[ "$n" = 0 ] && exec "$REAL" "$@"\n'
            "exit 1\n",
        )
        env = self.env(HOME=home, SOLSTONE_INSTALL_LANG="te", PATH=str(bindir) + ":" + os.environ["PATH"])
        self.refuse_run(
            "lock-acquired",
            [self.bootstrap, "--prefix", str(acquired)],
            env,
            "lock-acquired",
            [str(acquired / ".solstone-route.lock")],
        )

    def install_tree(self, version="1.0.22", setup="exit 0\n", extra=(), archive=None):
        prefix = self.fresh("pfx")
        home = self.fresh("home")
        env = self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te")
        if archive is None and version == "1.0.22" and setup == "exit 0\n":
            code, text = self.run(self.install_argv(prefix, ["--no-path", "--no-start", *extra]), env)
        else:
            built = archive or self.build_archive(version, setup)
            code, text = self.signed_env_install(
                prefix, *built, ["--no-path", "--no-start", *extra], env
            )
        if code != 0:
            raise RuntimeError(f"setup install failed {version} exit {code}: {text[-300:]}")
        return prefix, home, text

    def installed_tree_refusals(self):
        home_env_home = self.fresh("home")
        prefix, home, _text = self.install_tree()
        dpkg = self.fresh("dpkg")
        write_exe(dpkg / "dpkg-query", "#!/bin/sh\nprintf '%s' 'install ok installed'\nexit 0\n")
        env = self.env(
            HOME=str(home),
            SOLSTONE_INSTALL_LANG="te",
            PATH=str(dpkg) + ":" + os.environ["PATH"],
        )
        self.refuse_run(
            "both-routes",
            self.install_argv(prefix),
            env,
            "both-routes",
            [],
        )
        receipt = prefix / "install-receipt"
        saved = receipt.read_bytes()
        receipt.unlink()
        self.refuse_run(
            "lane-receipt",
            [self.bootstrap, "--prefix", str(prefix)],
            self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te"),
            "lane-receipt",
            [],
        )
        receipt.write_bytes(saved)
        release = Path(os.readlink(prefix / "current"))
        # readlink is relative
        release_path = prefix / os.readlink(prefix / "current") / ".release"
        original = release_path.read_text(encoding="utf-8")
        release_path.write_text(original.replace("min_bootstrap_revision=6", "min_bootstrap_revision=99"), encoding="utf-8")
        self.refuse_run(
            "installer-outdated",
            [self.bootstrap, "--prefix", str(prefix)],
            self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te"),
            "installer-outdated",
            ["6", "99"],
        )
        release_path.write_text("not-a-release-record\n", encoding="utf-8")
        code, text = self.run(
            [self.bootstrap, "--prefix", str(prefix)],
            self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te"),
        )
        hint = self.has_sentence(text, "te", "adopted-tree-hint", [])
        self.check("adopted-tree-hint", None if code == 2 and not hint else f"exit {code} {hint} {text[-200:]}")
        release_path.write_text(original, encoding="utf-8")

        empty = self.fresh("pkg")
        self.refuse_run(
            "package-route",
            [self.bootstrap, "--prefix", str(empty)],
            self.env(HOME=str(home_env_home), SOLSTONE_INSTALL_LANG="te", PATH=str(dpkg) + ":" + os.environ["PATH"]),
            "package-route",
            ["sudo apt upgrade solstone-journal"],
        )

    def prune_and_setup(self):
        versions = {"1.0.22": (self.archive, self.sha, self.release)}
        for version in ("1.0.23", "1.0.24", "1.0.25", "1.0.30"):
            versions[version] = self.build_archive(version, "exit 0\n")
        prefix = self.fresh("prune")
        home = self.fresh("home")
        env = self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te")
        for version in ("1.0.22", "1.0.23", "1.0.24", "1.0.25"):
            code, text = self.signed_env_install(
                prefix, *versions[version], ["--no-path", "--no-start"], env
            )
            if code != 0:
                self.fail("prune-one", f"{version} exit {code} {text[-200:]}")
                return
        problem = self.has_sentence(text, "te", "prune-one", ["1.0.25"])
        self.check("prune-one", problem)

        code, text = self.run(
            [self.install, "--prefix", str(prefix), "--prune"],
            env,
        )
        link = os.readlink(prefix / "current")
        count = len([name for name in (prefix / "versions").iterdir() if name.is_dir()])
        problem = None if code == 0 else f"exit {code} {text[-200:]}"
        if code == 0:
            problem = self.has_sentence(text, "te", "prune-retained", [str(count), link])
        self.check("prune-retained", problem)

        many_prefix = self.fresh("many")
        code, text = self.signed_env_install(many_prefix, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        if code != 0:
            self.fail("prune-many", f"base exit {code}")
            return
        current = many_prefix / os.readlink(many_prefix / "current")
        digest12 = current.name.rsplit("-", 1)[1]
        for older in ("1.0.19", "1.0.20", "1.0.21"):
            planted = many_prefix / "versions" / f"{older}-{digest12}"
            shutil.copytree(current, planted)
            rel = (planted / ".release").read_text(encoding="utf-8")
            rel = rel.replace("version=1.0.22", f"version={older}")
            rel = rel.replace(
                "bootstrap_filename=solstone-journal-1.0.22-install.sh",
                f"bootstrap_filename=solstone-journal-{older}-install.sh",
            )
            (planted / ".release").write_text(rel, encoding="utf-8")
        code, text = self.signed_env_install(many_prefix, *versions["1.0.23"], ["--no-path", "--no-start"], env)
        problem = None if code == 0 else f"exit {code} {text[-220:]}"
        if code == 0:
            removed_two = self.has_sentence(text, "te", "prune-many", ["2", "1.0.23"])
            removed_three = self.has_sentence(text, "te", "prune-many", ["3", "1.0.23"])
            problem = None if removed_two is None or removed_three is None else removed_two
        self.check("prune-many", problem)

        left = self.fresh("left")
        code, _text = self.signed_env_install(left, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        if code != 0:
            self.fail("prune-left", "base install failed")
        else:
            (left / "versions" / "not-a-version").mkdir()
            code, text = self.signed_env_install(left, *versions["1.0.23"], ["--no-path", "--no-start"], env)
            head = self.sentence("te", "prune-left", [""]).split("{1}")[0] if False else self.cats["te"]["prune-left"].split("{1}")[0]
            english_head = self.cats["en-US"]["prune-left"].split("{1}")[0]
            problem = None if code == 0 and head in text and english_head not in text else f"exit {code} {text[-220:]}"
            self.check("prune-left", problem)

        self.retry_prune(versions)
        self.setup_outcomes(versions)
        self.path_races(versions)
        self.version_races(versions)

    def retry_prune(self, versions):
        # After a successful install, prune runs in a subshell and a failure
        # there becomes prune-left. The refusal is the standalone --prune path.
        prefix = self.fresh("retry")
        home = self.fresh("home")
        env = self.env(HOME=str(home), SOLSTONE_INSTALL_LANG="te")
        code, text = self.signed_env_install(prefix, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        if code != 0:
            self.fail("prune-retry", f"base exit {code} {text[-160:]}")
            return
        current = prefix / os.readlink(prefix / "current")
        digest12 = current.name.rsplit("-", 1)[1]
        for older in ("1.0.19", "1.0.20", "1.0.21"):
            planted = prefix / "versions" / f"{older}-{digest12}"
            shutil.copytree(current, planted)
            rel = (planted / ".release").read_text(encoding="utf-8")
            rel = rel.replace("version=1.0.22", f"version={older}")
            rel = rel.replace(
                "bootstrap_filename=solstone-journal-1.0.22-install.sh",
                f"bootstrap_filename=solstone-journal-{older}-install.sh",
            )
            (planted / ".release").write_text(rel, encoding="utf-8")
        bindir = self.fresh("readlink")
        count = bindir / "count"
        count.write_text("0", encoding="utf-8")
        target = str(prefix / "current")
        write_exe(
            bindir / "readlink",
            "#!/bin/sh\n"
            f'REAL="{self.tools["readlink"]}"\n'
            f'TARGET="{target}"\n'
            'if [ "$1" = "$TARGET" ]; then\n'
            f'\tn=$(cat "{count}")\n'
            f'\tprintf %s\\n "$((n + 1))" > "{count}"\n'
            '\tif [ "$n" -ge 1 ]; then exit 1; fi\n'
            "fi\n"
            'exec "$REAL" "$@"\n',
        )
        env = self.env(
            HOME=str(home),
            SOLSTONE_INSTALL_LANG="te",
            PATH=str(bindir) + ":" + os.environ["PATH"],
        )
        code, text = self.run([self.bootstrap, "--prefix", str(prefix), "--prune"], env)
        problem = None if code == 2 else f"exit {code} {text[-250:]}"
        if code == 2:
            problem = self.has_refuse(text, "te", "prune-retry", [])
        self.check("prune-retry", problem)

    def setup_outcomes(self, versions):
        home = str(self.fresh("home"))
        env = self.env(HOME=home, SOLSTONE_INSTALL_LANG="te")
        built = self.build_archive("1.0.22", "exit 1\n")
        prefix = self.fresh("refused")
        code, text = self.signed_env_install(prefix, *built, ["--no-path"], env)
        problem = None if code == 2 else f"exit {code} {text[-220:]}"
        if code == 2:
            problem = self.has_refuse(text, "te", "setup-refused", [])
        self.check("setup-refused", problem)

        built = self.build_archive("1.0.22", "exit 3\n")
        prefix = self.fresh("pending")
        code, text = self.signed_env_install(prefix, *built, ["--no-path"], env)
        problem = None if code == 2 else f"exit {code} {text[-220:]}"
        if code == 2:
            problem = self.has_refuse(text, "te", "setup-pending", [])
        self.check("setup-pending", problem)

        built = self.build_archive("1.0.22", "exit 80\n")
        prefix = self.fresh("models")
        code, text = self.signed_env_install(prefix, *built, ["--no-path"], env)
        sentence = self.sentence("te", "models-unfinished", [str(prefix / "current"), "journal"])
        english = self.sentence("en-US", "models-unfinished", [str(prefix / "current"), "journal"])
        # The prefix is a literal on the printed line. It is not taken from
        # the translated sentence, so a catalog that drops it cannot stay green.
        failure_lines = [line for line in text.splitlines() if "setup-failed:" in line]
        problem = None
        if code != 80:
            problem = f"exit {code} {text[-220:]}"
        elif (
            len(failure_lines) != 1
            or failure_lines[0].count("setup-failed:") != 1
            or not failure_lines[0].startswith("setup-failed:")
        ):
            problem = f"prefix {failure_lines!r}"
        elif sentence not in failure_lines[0]:
            problem = "translated remainder missing"
        elif english != sentence and english in text:
            problem = "english models line"
        self.check("models-unfinished", problem)

        bindir = self.fresh("rm")
        write_exe(
            bindir / "rm",
            "#!/bin/sh\n"
            f'REAL="{self.tools["rm"]}"\n'
            'for arg in "$@"; do\n'
            '\tcase $arg in */current) exit 1 ;; esac\n'
            "done\n"
            'exec "$REAL" "$@"\n',
        )
        built = self.build_archive("1.0.22", "exit 1\n")
        prefix = self.fresh("unrestored")
        env = self.env(HOME=home, SOLSTONE_INSTALL_LANG="te", PATH=str(bindir) + ":" + os.environ["PATH"])
        code, text = self.signed_env_install(prefix, *built, ["--no-path"], env)
        problem = None if code == 2 else f"exit {code} {text[-220:]}"
        if code == 2:
            problem = self.has_refuse(text, "te", "setup-unrestored", [str(prefix / "current")])
        self.check("setup-unrestored", problem)

        bindir = self.fresh("sed")
        write_exe(
            bindir / "sed",
            "#!/bin/sh\n"
            f'REAL="{self.tools["sed"]}"\n'
            'for arg in "$@"; do\n'
            '\tcase $arg in *setup_status=complete*) exit 1 ;; esac\n'
            "done\n"
            'exec "$REAL" "$@"\n',
        )
        prefix = self.fresh("receipt")
        env = self.env(HOME=home, SOLSTONE_INSTALL_LANG="te", PATH=str(bindir) + ":" + os.environ["PATH"])
        code, text = self.signed_env_install(prefix, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        problem = None if code == 2 else f"exit {code} {text[-220:]}"
        if code == 2:
            problem = self.has_refuse(text, "te", "receipt-pending", [])
        self.check("receipt-pending", problem)

        first = self.fresh("flip")
        env = self.env(HOME=home, SOLSTONE_INSTALL_LANG="te")
        code, text = self.signed_env_install(first, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        if code != 0:
            self.fail("flip-unrestored", f"first exit {code}")
            return
        bindir = self.fresh("ln")
        write_exe(
            bindir / "ln",
            "#!/bin/sh\n"
            f'REAL="{self.tools["ln"]}"\n'
            'for arg in "$@"; do\n'
            '\t[ "$arg" = "-sfn" ] && exit 1\n'
            "done\n"
            'exec "$REAL" "$@"\n',
        )
        env = self.env(HOME=home, SOLSTONE_INSTALL_LANG="te", PATH=str(bindir) + ":" + os.environ["PATH"])
        code, text = self.signed_env_install(first, *versions["1.0.23"], ["--no-path", "--no-start"], env)
        problem = None if code == 2 else f"exit {code} {text[-220:]}"
        if code == 2:
            problem = self.has_refuse(text, "te", "flip-unrestored", [str(first / "current")])
        self.check("flip-unrestored", problem)

    def path_races(self, versions):
        home = str(self.fresh("home"))
        for name, body_exit in (("path-changed", "exit 1"), ("path-changed-leave", "exit 0")):
            bindir = self.fresh(name)
            write_exe(
                bindir / "mv",
                "#!/bin/sh\n"
                f'REAL="{self.tools["mv"]}"\n'
                'hit=0\n'
                'for arg in "$@"; do\n'
                '\tcase $arg in */.partial-*) hit=1 ;; esac\n'
                "done\n"
                'if [ "$hit" = 1 ]; then\n'
                f"\t{body_exit}\n"
                "fi\n"
                'exec "$REAL" "$@"\n',
            )
            prefix = self.fresh(name)
            env = self.env(HOME=home, SOLSTONE_INSTALL_LANG="te", PATH=str(bindir) + ":" + os.environ["PATH"])
            code, text = self.signed_env_install(prefix, *versions["1.0.22"], ["--no-path", "--no-start"], env)
            problem = None if code == 2 else f"exit {code} {text[-220:]}"
            if code == 2:
                problem = self.has_refuse(text, "te", name, [])
            self.check(name, problem)

        unfinished = self.fresh("unfinished")
        (unfinished / "versions" / ".partial-old").mkdir(parents=True)
        bindir = self.fresh("sha")
        mark = bindir / "planted"
        write_exe(
            bindir / "sha256sum",
            "#!/bin/sh\n"
            f'REAL="{self.tools["sha256sum"]}"\n'
            f'if [ ! -e "{mark}" ]; then\n'
            f'\tmkdir -p "{unfinished}/versions/planted"\n'
            f'\t: > "{mark}"\n'
            "fi\n"
            'exec "$REAL" "$@"\n',
        )
        env = self.env(HOME=home, SOLSTONE_INSTALL_LANG="te", PATH=str(bindir) + ":" + os.environ["PATH"])
        code, text = self.signed_env_install(unfinished, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        problem = None if code == 2 else f"exit {code} {text[-220:]}"
        if code == 2:
            problem = self.has_refuse(text, "te", "versions-changed", [str(unfinished)])
        self.check("versions-changed", problem)

        blocked = self.fresh("clear")
        (blocked / "versions" / ".partial-old").mkdir(parents=True)
        os.chmod(blocked / "versions", 0o555)
        code, text = self.signed_env_install(
            blocked,
            *versions["1.0.22"],
            ["--no-path", "--no-start"],
            self.env(HOME=home, SOLSTONE_INSTALL_LANG="te"),
        )
        problem = None if code == 2 else f"exit {code} {text[-220:]}"
        if code == 2:
            problem = self.has_refuse(text, "te", "unfinished-clear", [str(blocked)])
        self.check("unfinished-clear", problem)
        os.chmod(blocked / "versions", 0o755)

    def version_races(self, versions):
        home = str(self.fresh("home"))
        env = self.env(HOME=home, SOLSTONE_INSTALL_LANG="te")
        prefix = self.fresh("down")
        code, text = self.signed_env_install(prefix, *versions["1.0.30"], ["--no-path", "--no-start"], env)
        if code != 0:
            self.fail("downgrade", f"newer exit {code} {text[-160:]}")
        else:
            code, text = self.signed_env_install(prefix, *versions["1.0.22"], ["--no-path", "--no-start"], env)
            problem = None if code == 2 else f"exit {code} {text[-200:]}"
            if code == 2:
                problem = self.has_refuse(text, "te", "downgrade", ["1.0.22", "1.0.30"])
            self.check("downgrade", problem)

        prefix = self.fresh("cmp")
        code, _text = self.signed_env_install(prefix, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        if code != 0:
            self.fail("version-compare", "base install failed")
        else:
            bindir = self.fresh("awk")
            write_exe(
                bindir / "awk",
                "#!/bin/sh\n"
                f'REAL="{self.tools["awk"]}"\n'
                'for arg in "$@"; do\n'
                '\tcase $arg in *compare_component*) exit 2 ;; esac\n'
                "done\n"
                'exec "$REAL" "$@"\n',
            )
            code, text = self.signed_env_install(
                prefix,
                *versions["1.0.23"],
                ["--no-path", "--no-start"],
                self.env(HOME=home, SOLSTONE_INSTALL_LANG="te", PATH=str(bindir) + ":" + os.environ["PATH"]),
            )
            problem = None if code == 2 else f"exit {code} {text[-200:]}"
            if code == 2:
                problem = self.has_refuse(text, "te", "version-compare", ["1.0.23", "1.0.22"])
            self.check("version-compare", problem)

        base = self.fresh("ver")
        code, _text = self.signed_env_install(base, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        if code != 0:
            self.fail("version-not-dir", "base install failed")
            return
        archive, sha, release = versions["1.0.23"]
        digest = subprocess.check_output(["sha256sum", archive], text=True).split()[0]
        digest12 = digest[:12]
        link_parent = base / "versions"
        os.symlink("nowhere", link_parent / f"1.0.23-{digest12}")
        code, text = self.signed_env_install(base, archive, sha, release, ["--no-path", "--no-start"], env)
        problem = None if code == 2 else f"exit {code} {text[-200:]}"
        if code == 2:
            problem = self.has_refuse(text, "te", "version-not-dir", [])
        self.check("version-not-dir", problem)

        base = self.fresh("prov")
        code, _text = self.signed_env_install(base, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        if code != 0:
            self.fail("version-provenance", "base install failed")
            return
        planted = base / "versions" / f"1.0.23-{digest12}"
        planted.mkdir()
        code, text = self.signed_env_install(base, archive, sha, release, ["--no-path", "--no-start"], env)
        problem = None if code == 2 else f"exit {code} {text[-200:]}"
        if code == 2:
            problem = self.has_refuse(text, "te", "version-provenance", [])
        self.check("version-provenance", problem)

        base = self.fresh("newer")
        code, _text = self.signed_env_install(base, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        if code != 0:
            self.fail("newer-release", "base install failed")
            return
        dest = base / "versions" / f"1.0.23-{digest12}"
        shutil.copytree(base / os.readlink(base / "current"), dest)
        (dest / ".release").write_text(Path(release).read_text(encoding="utf-8"), encoding="utf-8")
        (dest / ".archive-sha256").write_text(digest + "\n", encoding="utf-8")
        (dest / "bin" / "journal").write_text("tampered\n", encoding="utf-8")
        code, text = self.signed_env_install(base, archive, sha, release, ["--no-path", "--no-start"], env)
        problem = None if code == 2 else f"exit {code} {text[-220:]}"
        if code == 2:
            problem = self.has_refuse(text, "te", "newer-release", [])
        self.check("newer-release", problem)

        verified = self.fresh("verified")
        code, text = self.signed_env_install(verified, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        if code != 0:
            self.fail("verified-installed", f"base {code}")
            return
        receipt = verified / "install-receipt"
        body = receipt.read_text(encoding="utf-8").replace(
            "signature_verification=verified", "signature_verification=skipped"
        )
        # A verified PQ line makes the next run refuse before the no-op path.
        body = "".join(line for line in body.splitlines(True) if not line.startswith("pq_verification="))
        receipt.write_text(body, encoding="utf-8")
        state = Path(home) / ".local" / "share" / "solstone" / "update-auth"
        if state.exists():
            shutil.rmtree(state)
        code, text = self.signed_env_install(verified, *versions["1.0.22"], ["--no-path", "--no-start"], env)
        sentence = self.sentence("te", "verified-installed", ["solstone-journal", "1.0.22", str(verified)])
        installed = self.sentence("te", "installed", ["solstone-journal", "1.0.22", str(verified)])
        problem = None
        if code != 0:
            problem = f"exit {code} {text[-200:]}"
        elif sentence not in text:
            problem = "verified line missing"
        elif installed in text:
            problem = "report_success also printed"
        self.check("verified-installed", problem)

    def oracle(self):
        home = str(self.fresh("home"))
        prefix = self.fresh("old-pfx")
        code, text = self.run(
            [self.bootstrap, "--prefix", str(prefix), "--not-a-flag"],
            self.env(HOME=home),
        )
        old_line = "unknown argument --not-a-flag"
        self.check(
            "english unknown-argument matches the previous script",
            None if code == 2 and old_line in text else f"new {code} {text[-160:]}",
        )
        new_prefix = self.fresh("new-pfx")
        new_home = self.fresh("new-home")
        new_code, new_text = self.run(
            self.install_argv(new_prefix, ["--no-path", "--no-start"]),
            self.env(HOME=str(new_home)),
        )
        needles = [
            "installed solstone-journal 1.0.22 at ",
            "lane=release",
            "current -> versions/1.0.22-",
            "PATH not updated (--no-path)",
            "then: journal --version",
        ]
        missing = [needle for needle in needles if needle not in new_text]
        self.check(
            "english success matches the previous script",
            None if new_code == 0 and not missing else f"new {new_code} missing {missing} {new_text[-180:]}",
        )

        # Success lines the scope names for malformed tags and locale variables.
        for name, extra in (
            ("malformed te_IN stays English", {"SOLSTONE_INSTALL_LANG": "te_IN.UTF-8"}),
            ("malformed list stays English", {"SOLSTONE_INSTALL_LANG": "de,fr"}),
            ("unset LC_ALL stays English", {"LC_ALL": "de_DE.UTF-8", "LANG": None}),
            ("LANG alone stays English", {"LANG": "de_DE.UTF-8", "LC_ALL": None}),
            ("LC_MESSAGES alone stays English", {"LC_MESSAGES": "de_DE.UTF-8", "LC_ALL": None, "LANG": None}),
            ("explicit en-US stays English", {"SOLSTONE_INSTALL_LANG": "en-US", "LANG": "te_IN.UTF-8"}),
        ):
            prefix = self.fresh("eng")
            code, text = self.run(
                self.install_argv(prefix, ["--no-path", "--no-start"]),
                self.env(HOME=str(self.fresh("home")), **extra),
            )
            head = "PATH not updated (--no-path)"
            telugu = self.sentence("te", "path-not-updated", [])
            self.check(
                name,
                None if code == 0 and head in text and telugu not in text else f"exit {code} {text[-160:]}",
            )
        shim = self.fresh("de-locale")
        write_exe(shim / "locale", "#!/bin/sh\nprintf '%s\\n' 'UTF-8'\n")
        prefix = self.fresh("te-de")
        code, text = self.run(
            self.install_argv(prefix, ["--no-path", "--no-start"]),
            self.env(
                HOME=str(self.fresh("home")),
                SOLSTONE_INSTALL_LANG="te",
                LC_ALL="de_DE.UTF-8",
                PATH=str(shim) + ":" + os.environ["PATH"],
            ),
        )
        self.check(
            "te with a German locale name speaks Telugu",
            None
            if code == 0 and self.sentence("te", "path-not-updated", []) in text
            else f"exit {code} {text[-160:]}",
        )


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", required=True)
    parser.add_argument("--base", required=True)
    parser.add_argument("--install", required=True)
    parser.add_argument("--bootstrap", required=True)
    parser.add_argument("--archive", required=True)
    parser.add_argument("--sha", required=True)
    parser.add_argument("--release", required=True)
    parser.add_argument("--rlm-trusted", required=True)
    parser.add_argument("--target", required=True)
    parser.add_argument("--secret", required=True)
    parser.add_argument("--minisign", required=True)
    parser.add_argument("--only", default="")
    args = parser.parse_args()
    driver = Driver(args)
    try:
        driver.static_checks()
        if not args.only:
            driver.cases()
        else:
            # Static checks always run. Named cases are filtered by replacing
            # check/fail to drop other names, then running everything. The
            # filter is for local debugging.
            original_check = driver.check
            original_fail = driver.fail
            original_ok = driver.ok

            def check(name, problem):
                if args.only not in name:
                    return
                original_check(name, problem)

            def fail(name, detail):
                if args.only not in name:
                    return
                original_fail(name, detail)

            def ok(name):
                if args.only not in name:
                    return
                original_ok(name)

            driver.check = check
            driver.fail = fail
            driver.ok = ok
            driver.cases()
    except Exception as exc:
        driver.fail("catalog driver", f"{type(exc).__name__}: {exc}")
        return 1
    failed = [item for item in driver.results if item[0] == "FAIL"]
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

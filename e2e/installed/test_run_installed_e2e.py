# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Self-contained unit tests for e2e/installed/run_installed_e2e.py."""

from __future__ import annotations

import base64
import contextlib
import hashlib
import io
import json
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile
import unittest
import zipfile

HERE = pathlib.Path(__file__).resolve().parent
REPO_ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
import run_installed_e2e as mod  # noqa: E402


def _sha256(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def _valid_minisign_pub() -> str:
    raw = b"Ed" + (b"\x11" * 40)
    return f"untrusted comment: test pubkey\n{base64.b64encode(raw).decode('ascii')}\n"


def _write_fake_repo(root: pathlib.Path, *, withheld_tag: str | None = None) -> pathlib.Path:
    repo = root / "repo"
    (repo / "packaging/keys").mkdir(parents=True)
    (repo / "packaging/keys/solstone-journal-release.pub").write_text(
        _valid_minisign_pub(), encoding="utf-8"
    )
    (repo / "tools/i18n").mkdir(parents=True)
    locales = [
        {"tag": "en", "tier": "source", "purpose": "ordinary", "production": "withheld"},
        {"tag": "en-US", "tier": "source", "purpose": "ordinary", "production": "released"},
        {"tag": "de", "tier": "release", "purpose": "ordinary", "production": "released"},
        {"tag": "ar-XB", "tier": "test", "purpose": "pseudo", "production": "withheld"},
        {"tag": "en-x-synth", "tier": "release", "purpose": "ordinary", "production": "released"},
    ]
    if withheld_tag is not None:
        locales.append(
            {
                "tag": withheld_tag,
                "tier": "draft",
                "purpose": "ordinary",
                "production": "withheld",
            }
        )
    (repo / "tools/i18n/locales.json").write_text(
        json.dumps({"locales": locales}), encoding="utf-8"
    )
    (repo / "i18n/catalog/source").mkdir(parents=True)
    (repo / "i18n/catalog/source/en-US.ftl").write_text(
        "journal.home.welcome = Welcome to your private personal journal\n",
        encoding="utf-8",
    )
    if withheld_tag is not None:
        tdir = repo / "i18n/catalog/translations" / withheld_tag
        tdir.mkdir(parents=True)
        (tdir / "messages.ftl").write_text(
            "journal.home.welcome = Draft withheld synthetic translation phrase\n",
            encoding="utf-8",
        )
    return repo


def _make_linux_dist(
    root: pathlib.Path,
    *,
    version: str = "2.0.106",
    target: str = "linux-x86_64",
    commit: str = "a" * 40,
    routes: tuple[str, ...] = ("en-US", "de"),
    launcher_langs: tuple[str, ...] = ("en-US", "de"),
    origin_host: str = "updates.solstone.app",
    extra_tar_member: tuple[tarfile.TarInfo, bytes] | None = None,
    dir_name: str = "dist-linux",
) -> pathlib.Path:
    dist = root / dir_name
    dist.mkdir(parents=True, exist_ok=True)
    tar_name = f"solstone-journal-{version}-{target}.tar.gz"
    tar_path = dist / tar_name
    core_blob = b"\x7fELF" + b"".join(
        f"/static/journal-catalog/{t}.js\x00".encode("ascii") for t in routes
    )
    launcher_lines = [
        "#!/bin/sh",
        "case ${SOLSTONE_LOCALE-} in",
        *[f"  {t}) language='{t}' ;;" for t in launcher_langs if t != "en-US"],
        "  *) language='en-US' ;;",
        "esac",
    ]
    launcher_blob = ("\n".join(launcher_lines) + "\n").encode("utf-8")

    with tarfile.open(tar_path, "w:gz") as tf:
        for rel, data, mode in (
            ("bin/solstone", launcher_blob, 0o755),
            ("bin/solstone-core", core_blob, 0o755),
        ):
            info = tarfile.TarInfo(rel)
            info.size = len(data)
            info.mode = mode
            tf.addfile(info, io.BytesIO(data))
        if extra_tar_member is not None:
            ti, payload = extra_tar_member
            tf.addfile(ti, io.BytesIO(payload) if payload else None)

    install_name = f"solstone-journal-{version}-install.sh"
    (dist / install_name).write_text(
        f"#!/bin/sh\nORIGIN_HOST={origin_host}\n# loopback http://127.0.0.1:5015 is allowed\n",
        encoding="utf-8",
    )
    rel_name = f"solstone-journal-{version}-{target}.release"
    (dist / rel_name).write_text(
        "\n".join(
            [
                "product=solstone-journal",
                f"version={version}",
                f"target={target}",
                f"commit={commit}",
                "upgrade_epoch=journal-v2",
                f"bootstrap_filename={install_name}",
            ]
        )
        + "\n",
        encoding="utf-8",
    )
    sha_name = f"solstone-journal-{version}-{target}.sha256"
    sha_entries = {}
    for fname in (tar_name, rel_name, install_name):
        sha_entries[fname] = _sha256(dist / fname)
    (dist / sha_name).write_text(
        "".join(f"{digest}  {fname}\n" for fname, digest in sha_entries.items()),
        encoding="utf-8",
    )
    sha_entries[sha_name] = _sha256(dist / sha_name)
    manifest = {
        "product": "solstone-journal",
        "version": version,
        "target": target,
        "files": sha_entries,
    }
    (dist / f"solstone-journal-{version}-{target}.manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
    )
    return dist


def _make_windows_dist(
    root: pathlib.Path,
    *,
    version: str = "2.0.106",
    target: str = "windows-x86_64",
    routes: tuple[str, ...] = ("en-US", "de"),
    journal_app_bytes: bytes = b"Welcome to your private personal journal",
    dir_name: str = "dist-win",
) -> pathlib.Path:
    dist = root / dir_name
    dist.mkdir(parents=True, exist_ok=True)
    nupkg_name = (
        f"SolstoneJournal-{version}-win-arm64-full.nupkg"
        if target == "windows-aarch64"
        else f"SolstoneJournal-{version}-full.nupkg"
    )
    setup_name = f"solstone-journal-{version}-{target}-setup.exe"
    sha_name = f"solstone-journal-{version}-{target}.sha256"

    core_blob = b"MZ" + b"".join(
        f"/static/journal-catalog/{t}.js\x00".encode("ascii") for t in routes
    )
    with zipfile.ZipFile(dist / nupkg_name, "w") as zf:
        zf.writestr("lib/app/bin/solstone-core.exe", core_blob)
        zf.writestr("lib/app/bin/journal-app.exe", journal_app_bytes)
    (dist / setup_name).write_bytes(b"MZ-fake-setup")
    files = {
        setup_name: _sha256(dist / setup_name),
        nupkg_name: _sha256(dist / nupkg_name),
    }
    (dist / sha_name).write_text(
        "".join(f"{digest}  {fname}\n" for fname, digest in files.items()),
        encoding="utf-8",
    )
    files[sha_name] = _sha256(dist / sha_name)
    manifest = {
        "product": "solstone-journal",
        "version": version,
        "target": target,
        "files": files,
    }
    (dist / f"solstone-journal-{version}-{target}.manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
    )
    return dist


class InstalledE2ETests(unittest.TestCase):
    def test_classifier_rules_reference_real_repo_paths(self) -> None:
        for prefixes, _, label in mod.CLASSIFIER_RULES:
            for prefix in prefixes:
                target = REPO_ROOT / prefix
                self.assertTrue(
                    target.exists(),
                    f"CLASSIFIER_RULES ({label}) path does not exist in repo: {prefix}",
                )

    def test_classify_changed_files_scoping(self) -> None:
        # Pure internal crate outside installed-E2E surface stays smoke-only
        checks, reasons = mod.classify_changed_files(
            ["core/crates/solstone-core-sense/src/lib.rs"]
        )
        self.assertEqual(checks, ["package-integrity", "update-boundary"])
        self.assertEqual(reasons, {})

        # i18n change adds locale-withholding
        checks, reasons = mod.classify_changed_files(["i18n/catalog/source/en-US.ftl"])
        self.assertIn("locale-withholding", checks)
        self.assertIn("i18n/catalog", reasons)

        # Packaging + CLI adds upgrade-safety + cli-surface
        checks, _ = mod.classify_changed_files(
            ["packaging/keys/solstone-journal-release.pub", "scripts/root-launchers/solstone"]
        )
        self.assertIn("upgrade-safety", checks)
        self.assertIn("cli-surface", checks)

        # e2e/installed change selects full suite
        checks, _ = mod.classify_changed_files(["e2e/installed/run_installed_e2e.py"])
        self.assertEqual(checks, list(mod.ALL_CHECKS))

    def test_linux_and_windows_full_static_pass_and_multiarch_target_selection(
        self,
    ) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            repo = _write_fake_repo(root)
            dist = _make_linux_dist(root, target="linux-x86_64", dir_name="multi")
            _make_linux_dist(root, target="linux-aarch64", dir_name="multi")
            # Native sidecar manifest must be ignored
            (dist / "native-solstone-journal-2.0.106-linux-x86_64.manifest.json").write_text(
                "{}", encoding="utf-8"
            )
            out_dir = root / "out-x64"
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                rc = mod.main(
                    [
                        "--platform",
                        "linux",
                        "--target",
                        "linux-x86_64",
                        "--suite",
                        "full",
                        "--repo-root",
                        str(repo),
                        "--dist-dir",
                        str(dist),
                        "--out",
                        str(out_dir),
                    ]
                )
            self.assertEqual(rc, 0, buf.getvalue())
            summary = json.loads((out_dir / "summary.json").read_text(encoding="utf-8"))
            self.assertEqual(summary["schema"], mod.SCHEMA)
            self.assertEqual(summary["verdict"], "PASS")
            self.assertEqual(summary["target"], "linux-x86_64")

            # Windows x64 + ARM64 (-win-arm64-full.nupkg) both pass
            for win_target in ("windows-x86_64", "windows-aarch64"):
                with self.subTest(win_target=win_target):
                    wdist = _make_windows_dist(
                        root, target=win_target, dir_name=f"w-{win_target}"
                    )
                    wout = root / f"out-{win_target}"
                    wbuf = io.StringIO()
                    with contextlib.redirect_stdout(wbuf):
                        wrc = mod.main(
                            [
                                "--platform",
                                "windows",
                                "--target",
                                win_target,
                                "--suite",
                                "full",
                                "--repo-root",
                                str(repo),
                                "--dist-dir",
                                str(wdist),
                                "--out",
                                str(wout),
                            ]
                        )
                    self.assertEqual(wrc, 0, wbuf.getvalue())

    def test_locale_withholding_two_directional_twins(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            repo = _write_fake_repo(root, withheld_tag="pt-BR")

            # 1. Planted withheld route ar-XB.js fails Linux check
            d_leaked = _make_linux_dist(
                root, routes=("en-US", "de", "ar-XB"), dir_name="d-leaked"
            )
            mpath, mdoc = mod.select_manifest(d_leaked, platform="linux")
            verdict, details = mod.check_locale_withholding(
                repo_root=repo, dist_dir=d_leaked, platform="linux", manifest=mdoc
            )
            self.assertEqual(verdict, "FAIL")
            self.assertIn("ar-XB", str(details["errors"]))

            # 2. Missing en-US route (opaque/empty binary) fails positive control
            d_opaque = _make_linux_dist(root, routes=(), dir_name="d-opaque")
            _, mdoc_op = mod.select_manifest(d_opaque, platform="linux")
            verdict, details = mod.check_locale_withholding(
                repo_root=repo, dist_dir=d_opaque, platform="linux", manifest=mdoc_op
            )
            self.assertEqual(verdict, "FAIL")
            self.assertIn("en-US", str(details["errors"]))

            # 3. Windows journal-app.exe planting withheld string fails, and missing en-US fails
            w_leak = _make_windows_dist(
                root,
                journal_app_bytes=b"Welcome to your private personal journal\nDraft withheld synthetic translation phrase",
                dir_name="w-leak",
            )
            _, wmdoc = mod.select_manifest(w_leak, platform="windows")
            verdict, details = mod.check_locale_withholding(
                repo_root=repo, dist_dir=w_leak, platform="windows", manifest=wmdoc
            )
            self.assertEqual(verdict, "FAIL")
            self.assertIn("pt-BR", str(details["errors"]))

            w_no_en = _make_windows_dist(
                root, journal_app_bytes=b"opaque-bytes-no-english", dir_name="w-no-en"
            )
            _, wmdoc2 = mod.select_manifest(w_no_en, platform="windows")
            verdict, _ = mod.check_locale_withholding(
                repo_root=repo, dist_dir=w_no_en, platform="windows", manifest=wmdoc2
            )
            self.assertEqual(verdict, "FAIL")

    def test_tar_hardlink_device_symlink_and_minisign_and_install_origin_negative_twins(
        self,
    ) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            repo = _write_fake_repo(root)

            # Hardlink traversal
            hlink = tarfile.TarInfo("bin/hardlink")
            hlink.type = tarfile.LNKTYPE
            hlink.linkname = "../etc/passwd"
            d_hlink = _make_linux_dist(root, extra_tar_member=(hlink, b""), dir_name="d-hlink")
            mp, md = mod.select_manifest(d_hlink, platform="linux")
            v, det = mod.check_package_integrity(
                dist_dir=d_hlink,
                platform="linux",
                manifest_path=mp,
                manifest=md,
                expect_version=None,
                expect_commit=None,
            )
            self.assertEqual(v, "FAIL")
            self.assertIn("hardlink", str(det["errors"]))

            # FIFO member
            fifo = tarfile.TarInfo("bin/pipe")
            fifo.type = tarfile.FIFOTYPE
            d_fifo = _make_linux_dist(root, extra_tar_member=(fifo, b""), dir_name="d-fifo")
            mp, md = mod.select_manifest(d_fifo, platform="linux")
            v, det = mod.check_package_integrity(
                dist_dir=d_fifo,
                platform="linux",
                manifest_path=mp,
                manifest=md,
                expect_version=None,
                expect_commit=None,
            )
            self.assertEqual(v, "FAIL")
            self.assertIn("device/FIFO", str(det["errors"]))

            # Escaping symlink
            sym = tarfile.TarInfo("bin/escape")
            sym.type = tarfile.SYMTYPE
            sym.linkname = "../../etc/shadow"
            d_sym = _make_linux_dist(root, extra_tar_member=(sym, b""), dir_name="d-sym")
            mp, md = mod.select_manifest(d_sym, platform="linux")
            v, det = mod.check_package_integrity(
                dist_dir=d_sym,
                platform="linux",
                manifest_path=mp,
                manifest=md,
                expect_version=None,
                expect_commit=None,
            )
            self.assertEqual(v, "FAIL")
            self.assertIn("symlink", str(det["errors"]))

            # Non-production ORIGIN_HOST in install.sh fails update-boundary
            d_bad_origin = _make_linux_dist(
                root, origin_host="staging-updates.solstone.app", dir_name="d-bad-origin"
            )
            _, md_bo = mod.select_manifest(d_bad_origin, platform="linux")
            v, det = mod.check_update_boundary(
                repo_root=repo,
                dist_dir=d_bad_origin,
                platform="linux",
                manifest=md_bo,
                expect_commit=None,
            )
            self.assertEqual(v, "FAIL")
            self.assertIn("ORIGIN_HOST", str(det["errors"]))

            d_ok = _make_linux_dist(root, dir_name="d-ok-for-key")
            _, md_ok = mod.select_manifest(d_ok, platform="linux")

            # Empty 0-byte pubkey must fail update-boundary (never silent PASS)
            (repo / "packaging/keys/solstone-journal-release.pub").write_text("", encoding="utf-8")
            v_empty_key, det_ek = mod.check_update_boundary(
                repo_root=repo,
                dist_dir=d_ok,
                platform="linux",
                manifest=md_ok,
                expect_commit=None,
            )
            self.assertEqual(v_empty_key, "FAIL")
            self.assertIn("invalid minisign", str(det_ek["errors"]))

            # Bad minisign key prefix (not b"Ed") fails update-boundary
            (repo / "packaging/keys/solstone-journal-release.pub").write_text(
                f"untrusted comment: bad\n{base64.b64encode(b'XX' + b'0' * 40).decode()}\n",
                encoding="utf-8",
            )
            v, det = mod.check_update_boundary(
                repo_root=repo,
                dist_dir=d_ok,
                platform="linux",
                manifest=md_ok,
                expect_commit=None,
            )
            self.assertEqual(v, "FAIL")
            self.assertIn("b'Ed'", str(det["errors"]))

    def test_port_5015_and_7657_refused_and_live_stub_cli_daemon_upgrade(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            repo = _write_fake_repo(root)
            dist = _make_linux_dist(root, version="2.0.106", dir_name="cand")
            served = _make_linux_dist(root, version="2.0.105", dir_name="served")

            # Ports 5015 and 7657 refused unconditionally (exit 2)
            for flag, bad_port in (
                ("--port", "5015"),
                ("--port", "7657"),
                ("--direct-port", "5015"),
                ("--direct-port", "7657"),
            ):
                with self.subTest(flag=flag, bad_port=bad_port):
                    with contextlib.redirect_stderr(io.StringIO()):
                        rc = mod.main(
                            ["--platform", "linux", "--plan", flag, bad_port]
                        )
                    self.assertEqual(rc, 2)

            # Synthetic host-runnable launcher + core binary proving exact CLI & supervisor argv
            bin_dir = root / "bin"
            bin_dir.mkdir()
            argv_log = root / "supervisor-argvs.jsonl"
            (bin_dir / "solstone").write_text(
                "#!/bin/sh\n"
                'if [ "$1" = "--version" ]; then echo "solstone 2.0.106"; exit 0; fi\n'
                'if [ "$1" = "--help" ]; then echo "usage: solstone"; exit 0; fi\n'
                "exit 1\n",
                encoding="utf-8",
            )
            os.chmod(bin_dir / "solstone", 0o755)
            (bin_dir / "solstone-core").write_text(
                f"#!{sys.executable}\n"
                "import http.server, json, signal, sys\n"
                "args = sys.argv[1:]\n"
                'if args == ["--version"]:\n'
                '    print("solstone-core 2.0.106")\n'
                "    sys.exit(0)\n"
                'if args in (["doctor", "--help"], ["supervisor", "--help"]):\n'
                '    print("help ok")\n'
                "    sys.exit(0)\n"
                'if args and args[0] == "supervisor":\n'
                f"    with open({str(argv_log)!r}, 'a', encoding='utf-8') as fh:\n"
                "        fh.write(json.dumps(args) + '\\n')\n"
                "    port = int(args[-1])\n"
                "    class H(http.server.BaseHTTPRequestHandler):\n"
                "        def do_GET(self):\n"
                '            if self.path in ("/", "/static/journal-catalog/en-US.js"):\n'
                "                self.send_response(200); self.end_headers(); self.wfile.write(b'ok')\n"
                "            else:\n"
                "                self.send_response(404); self.end_headers()\n"
                "        def log_message(self, *a): return\n"
                "    srv = http.server.HTTPServer(('127.0.0.1', port), H)\n"
                "    signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))\n"
                "    srv.serve_forever()\n"
                "sys.exit(2)\n",
                encoding="utf-8",
            )
            os.chmod(bin_dir / "solstone-core", 0o755)

            out_dir = root / "live-out"
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                rc = mod.main(
                    [
                        "--platform",
                        "linux",
                        "--suite",
                        "full",
                        "--repo-root",
                        str(repo),
                        "--dist-dir",
                        str(dist),
                        "--served-dist-dir",
                        str(served),
                        "--installed-bin-dir",
                        str(bin_dir),
                        "--require-live",
                        "--out",
                        str(out_dir),
                    ]
                )
            self.assertEqual(rc, 0, buf.getvalue())
            summary = json.loads((out_dir / "summary.json").read_text(encoding="utf-8"))
            self.assertEqual(summary["verdict"], "PASS")
            self.assertTrue(all(c["verdict"] == "PASS" for c in summary["checks"]))

            sup_invocations = [
                json.loads(line)
                for line in argv_log.read_text(encoding="utf-8").splitlines()
                if line.strip()
            ]
            # 1 for daemon-health + 2 for upgrade-safety restart cycle
            self.assertEqual(len(sup_invocations), 3)
            for inv in sup_invocations:
                self.assertIn("--direct-port", inv)
                self.assertIn("--no-spl", inv)
                self.assertIn("--no-daily", inv)
                self.assertIn("--no-cortex", inv)
                self.assertIn("--no-schedule", inv)
                dp = int(inv[inv.index("--direct-port") + 1])
                p = int(inv[-1])
                self.assertNotIn(dp, mod.FORBIDDEN_PORTS)
                self.assertNotIn(p, mod.FORBIDDEN_PORTS)
                self.assertNotEqual(dp, p)

            # Refuses existing --out (exit 2)
            with contextlib.redirect_stderr(io.StringIO()):
                rc_dup = mod.main(
                    [
                        "--platform",
                        "linux",
                        "--repo-root",
                        str(repo),
                        "--dist-dir",
                        str(dist),
                        "--out",
                        str(out_dir),
                    ]
                )
            self.assertEqual(rc_dup, 2)

            # Downgrade against newer served-dist-dir fails upgrade-safety
            newer_served = _make_linux_dist(root, version="2.0.107", dir_name="newer")
            _, md = mod.select_manifest(dist, platform="linux")
            v_down, det_down = mod.check_upgrade_safety(
                platform="linux",
                manifest=md,
                served_dist_dir=newer_served,
                bin_dir=None,
                port=None,
                direct_port=None,
                require_live=False,
            )
            self.assertEqual(v_down, "FAIL")
            self.assertIn("2.0.107", str(det_down["errors"]))

    def test_changed_area_commands_emits_installed_e2e_on_non_crate_diff(self) -> None:
        script = REPO_ROOT / "scripts/changed_area_commands.sh"
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            env = {
                **os.environ,
                "GIT_AUTHOR_NAME": "Test",
                "GIT_AUTHOR_EMAIL": "test@example.com",
                "GIT_COMMITTER_NAME": "Test",
                "GIT_COMMITTER_EMAIL": "test@example.com",
            }
            subprocess.run(["git", "-C", str(root), "init", "-q", "-b", "main"], env=env, check=True)
            (root / "packaging").mkdir()
            (root / "packaging/README.txt").write_text("v1\n", encoding="utf-8")
            subprocess.run(["git", "-C", str(root), "add", "."], env=env, check=True)
            subprocess.run(["git", "-C", str(root), "commit", "-q", "-m", "init"], env=env, check=True)
            base_sha = subprocess.run(
                ["git", "-C", str(root), "rev-parse", "HEAD"],
                capture_output=True,
                text=True,
                check=True,
            ).stdout.strip()
            subprocess.run(
                ["git", "-C", str(root), "update-ref", "refs/remotes/origin/main", base_sha],
                check=True,
            )
            (root / "packaging/README.txt").write_text("v2\n", encoding="utf-8")
            proc = subprocess.run(
                ["sh", str(script)],
                cwd=root,
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(proc.returncode, 0, proc.stderr)
            self.assertIn("make check-installed-e2e-unit", proc.stdout)
            self.assertIn("run_installed_e2e.py", proc.stdout)

    def test_security_and_correctness_regressions(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            repo = _write_fake_repo(root, withheld_tag="ja")
            # Add a non-ASCII CJK withheld translation (no ASCII spaces) and extra English string
            (repo / "i18n/windows-app/source").mkdir(parents=True, exist_ok=True)
            (repo / "i18n/windows-app/source/en-US.ftl").write_text(
                "win.a = Welcome to your private personal journal\n"
                "win.z = ZZZ Untranslated fallback string outside first forty\n",
                encoding="utf-8",
            )
            ja_dir = repo / "i18n/windows-app/translations/ja"
            ja_dir.mkdir(parents=True, exist_ok=True)
            (ja_dir / "messages.ftl").write_text(
                "win.a = あなたのプライベートジャーナルへようこそ\n"
                "win.z = ZZZ Untranslated fallback string outside first forty\n",
                encoding="utf-8",
            )

            # 1a. Trailing-slash symlink escape bypass refused
            sym_slash = tarfile.TarInfo("escape/")
            sym_slash.type = tarfile.SYMTYPE
            sym_slash.linkname = "../etc/passwd"
            d_slash = _make_linux_dist(root, extra_tar_member=(sym_slash, b""), dir_name="d-slash")
            mp, md = mod.select_manifest(d_slash, platform="linux")
            v, det = mod.check_package_integrity(
                dist_dir=d_slash, platform="linux", manifest_path=mp, manifest=md,
                expect_version=None, expect_commit=None,
            )
            self.assertEqual(v, "FAIL")
            self.assertIn("symlink", str(det["errors"]))

            # 1b. Symlink-then-child traversal refused
            t_path = root / "chain.tar.gz"
            with tarfile.open(t_path, "w:gz") as tf:
                for rel, data in (("bin/solstone", b"#!/bin/sh\n"), ("bin/solstone-core", b"\x7fELF")):
                    ti = tarfile.TarInfo(rel)
                    ti.size = len(data)
                    tf.addfile(ti, io.BytesIO(data))
                s1 = tarfile.TarInfo("a/b/sub")
                s1.type = tarfile.SYMTYPE
                s1.linkname = "../.."
                tf.addfile(s1)
                s2 = tarfile.TarInfo("a/b/sub/child")
                s2.size = 1
                tf.addfile(s2, io.BytesIO(b"x"))
            errs, _ = mod._inspect_linux_tar(t_path)
            self.assertTrue(any("traverses earlier symlink" in e for e in errs), errs)

            # 1c. Directory masquerading as bin/solstone refused
            t_dir = root / "dirbin.tar.gz"
            with tarfile.open(t_dir, "w:gz") as tf:
                d1 = tarfile.TarInfo("bin/solstone")
                d1.type = tarfile.DIRTYPE
                tf.addfile(d1)
                c1 = tarfile.TarInfo("bin/solstone-core")
                c1.size = 4
                tf.addfile(c1, io.BytesIO(b"\x7fELF"))
            errs_d, _ = mod._inspect_linux_tar(t_dir)
            self.assertTrue(any("bin/solstone" in e for e in errs_d), errs_d)

            # 1d. Zip symlink & unanchored foo-bin/solstone-core.exe refused
            z_sym = root / "sym.nupkg"
            with zipfile.ZipFile(z_sym, "w") as zf:
                zi = zipfile.ZipInfo("lib/app/bin/solstone-core.exe")
                zi.external_attr = (0o120777 << 16)
                zf.writestr(zi, "target")
            errs_z, _ = mod._inspect_windows_nupkg(z_sym)
            self.assertTrue(any("symlink" in e for e in errs_z), errs_z)

            z_pref = root / "pref.nupkg"
            with zipfile.ZipFile(z_pref, "w") as zf:
                zf.writestr("lib/app/foo-bin/solstone-core.exe", b"MZ")
            errs_p, _ = mod._inspect_windows_nupkg(z_pref)
            self.assertTrue(any("missing regular file" in e for e in errs_p), errs_p)

            # 2. Target traversal in manifest and --target glob injection refused
            with contextlib.redirect_stderr(io.StringIO()):
                rc_glob = mod.main(["--platform", "linux", "--target", "linux-*", "--plan"])
            self.assertEqual(rc_glob, 2)
            bad_m_dir = root / "bad-target"
            bad_m_dir.mkdir()
            (bad_m_dir / "solstone-journal-2.0.106-linux-x86_64.manifest.json").write_text(
                json.dumps({
                    "product": "solstone-journal",
                    "version": "2.0.106",
                    "target": "linux-../../etc",
                    "files": {"a": "0" * 64},
                }),
                encoding="utf-8",
            )
            with self.assertRaises(ValueError):
                mod.select_manifest(bad_m_dir, platform="linux")

            # 3. Dangling symlink --out exits 2; corrupt --extract-live writes FAIL receipt (exit 1)
            d_live = _make_linux_dist(root, dir_name="d-live-bad")
            (d_live / "solstone-journal-2.0.106-linux-x86_64.tar.gz").write_bytes(b"not-gzip")
            dangling = root / "dangling-out"
            dangling.symlink_to(root / "nonexistent-target")
            with contextlib.redirect_stderr(io.StringIO()):
                rc_d = mod.main([
                    "--platform", "linux", "--repo-root", str(repo),
                    "--dist-dir", str(d_live), "--out", str(dangling),
                ])
            self.assertEqual(rc_d, 2)

            ex_out = root / "extract-fail-out"
            with contextlib.redirect_stdout(io.StringIO()):
                rc_ex = mod.main([
                    "--platform", "linux", "--repo-root", str(repo),
                    "--dist-dir", str(d_live), "--extract-live", "--out", str(ex_out),
                ])
            self.assertEqual(rc_ex, 1)
            ex_sum = json.loads((ex_out / "summary.json").read_text(encoding="utf-8"))
            self.assertEqual(ex_sum["verdict"], "FAIL")
            self.assertEqual(ex_sum["checks"][0]["name"], "extract-live")

            # 4. CJK non-ASCII withheld needle caught, untranslated English fallback NOT false-flagged
            w_cjk_leak = _make_windows_dist(
                root,
                journal_app_bytes="Welcome to your private personal journal\nあなたのプライベートジャーナルへようこそ".encode("utf-8"),
                dir_name="w-cjk-leak",
            )
            _, wmd_cjk = mod.select_manifest(w_cjk_leak, platform="windows")
            v_cjk, det_cjk = mod.check_locale_withholding(
                repo_root=repo, dist_dir=w_cjk_leak, platform="windows", manifest=wmd_cjk
            )
            self.assertEqual(v_cjk, "FAIL")
            self.assertIn("ja", str(det_cjk["errors"]))

            w_en_fallback = _make_windows_dist(
                root,
                journal_app_bytes=b"Welcome to your private personal journal\nZZZ Untranslated fallback string outside first forty",
                dir_name="w-en-fb",
            )
            _, wmd_fb = mod.select_manifest(w_en_fallback, platform="windows")
            v_fb, det_fb = mod.check_locale_withholding(
                repo_root=repo, dist_dir=w_en_fallback, platform="windows", manifest=wmd_fb
            )
            self.assertEqual(v_fb, "PASS", det_fb)

            # 5. git_changed_files sees uncommitted tracked edits and rejects leading-dash refs
            grepo = root / "grepo"
            grepo.mkdir()
            env = {
                **os.environ,
                "GIT_AUTHOR_NAME": "T", "GIT_AUTHOR_EMAIL": "t@e.c",
                "GIT_COMMITTER_NAME": "T", "GIT_COMMITTER_EMAIL": "t@e.c",
            }
            subprocess.run(["git", "-C", str(grepo), "init", "-q", "-b", "main"], env=env, check=True)
            (grepo / "Makefile").write_text("all:\n", encoding="utf-8")
            subprocess.run(["git", "-C", str(grepo), "add", "Makefile"], env=env, check=True)
            subprocess.run(["git", "-C", str(grepo), "commit", "-q", "-m", "init"], env=env, check=True)
            (grepo / "Makefile").write_text("all:\n\t@true\n", encoding="utf-8")
            self.assertEqual(mod.git_changed_files(grepo, "HEAD"), ["Makefile"])
            with self.assertRaises(mod.PreconditionError):
                mod.git_changed_files(grepo, "--output=/tmp/x")

            # 6. Supervisor HTTP 500 fails (not false-PASS) and process-group grandchild is reaped
            bad_bin = root / "bad-sup-bin"
            bad_bin.mkdir()
            child_pid_file = root / "grandchild.pid"
            (bad_bin / "solstone-core").write_text(
                f"#!{sys.executable}\n"
                "import http.server, subprocess, sys\n"
                "args = sys.argv[1:]\n"
                "child = subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(60)'])\n"
                f"open({str(child_pid_file)!r}, 'w').write(str(child.pid))\n"
                "port = int(args[-1])\n"
                "class H(http.server.BaseHTTPRequestHandler):\n"
                "    def do_GET(self): self.send_response(500); self.end_headers()\n"
                "    def log_message(self, *a): return\n"
                "http.server.HTTPServer(('127.0.0.1', port), H).serve_forever()\n",
                encoding="utf-8",
            )
            os.chmod(bad_bin / "solstone-core", 0o755)
            v_500, det_500 = mod.check_daemon_health(
                repo_root=repo, bin_dir=bad_bin, port=None, direct_port=None, require_live=True
            )
            self.assertEqual(v_500, "FAIL", det_500)
            self.assertIn("HTTP 500", str(det_500["errors"]))
            self.assertTrue(child_pid_file.is_file(), "grandchild pid file was not written")
            gpid = int(child_pid_file.read_text().strip())
            with self.assertRaises(ProcessLookupError):
                os.kill(gpid, 0)

            # 7. --require-live + --served-dist-dir without live binaries FAILS upgrade-safety
            d_up = _make_linux_dist(root, version="2.0.106", dir_name="d-up")
            d_sv = _make_linux_dist(root, version="2.0.105", dir_name="d-sv")
            _, md_up = mod.select_manifest(d_up, platform="linux")
            v_req, _ = mod.check_upgrade_safety(
                platform="linux", manifest=md_up, served_dist_dir=d_sv,
                bin_dir=None, port=None, direct_port=None, require_live=True,
            )
            self.assertEqual(v_req, "FAIL")


if __name__ == "__main__":
    unittest.main()

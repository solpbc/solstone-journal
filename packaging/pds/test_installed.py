# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Exercise the installed pair without publishing an identity."""
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import time


def exercise(cli, temp):
    journal = temp / "first"
    journal.mkdir()
    archive = temp / "snapshot"
    host = "personal.example.org"
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = str(sock.getsockname()[1])

    def run(*args, fail=False, data=None):
        p = subprocess.run([cli, "journal", "pds", *args], cwd=temp, text=True,
                           env=dict(os.environ, SOLSTONE_JOURNAL=str(journal)),
                           input=data, capture_output=True, timeout=65)
        if (p.returncode != 0) != fail:
            raise AssertionError((args, p.returncode, p.stderr))
        return p.stdout.strip()

    def key(value):
        config = journal / "config"
        config.mkdir(exist_ok=True)
        (config / "journal.json").write_text(json.dumps({"backup": {
            "enabled": False, "confirmed_recovery_key": True, "recovery_key": value*64}}))

    def serve():
        p = subprocess.Popen([cli, "journal", "pds", "start"], cwd=temp,
                             env=dict(os.environ, SOLSTONE_JOURNAL=str(journal)))
        try:
            # The bootstrap owns .pds.lock until the helper and database
            # are ready. Allow the worker its 60s readiness window plus CLI startup.
            deadline = time.monotonic() + 65
            while True:
                assert p.poll() is None, "server exited before readiness"
                try:
                    status = run("status")
                except AssertionError as exc:
                    if "could not lock this journal's PDS" not in str(exc):
                        raise
                    status = "starting"
                if status == "running":
                    break
                assert time.monotonic() < deadline, status
                time.sleep(.25)
            assert run("invite")
            run("backup", archive, fail=True)
            run("start", fail=True)
            # A caller waiting for credentials cannot block stop or turn a
            # previously checked but now disconnected route into a signup.
            waiting = subprocess.Popen(
                [cli, "journal", "pds", "signup", "--confirm", host], cwd=temp,
                env=dict(os.environ, SOLSTONE_JOURNAL=str(journal)),
                stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                stderr=subprocess.PIPE, text=True)
            try:
                time.sleep(.25)
                assert waiting.poll() is None
                run("stop")
                output, _ = waiting.communicate("{}", timeout=10)
                assert waiting.returncode and not output
            finally:
                if waiting.poll() is None:
                    waiting.kill()
                    waiting.wait()
            assert p.wait(timeout=10) == 0
        finally:
            if p.poll() is None:
                p.kill()
                p.wait()
        assert run("status") == "stopped"

    key("A")
    run("init", host, port)
    run("serve", "--confirm", host, "--tunnel-port", port, fail=True)
    assert not (journal / "pds/live").exists()
    run("migrations", "off")
    serve()
    metadata = journal / "pds/live/control.json"
    public = json.loads(metadata.read_text())["recovery"]
    assert public == "did:key:zDnaeTMYWiHkDYpy33X9Sx4NWiPMyQ72nHbw89qxKAtsC9XQv"
    key("B")
    run("backup", archive, fail=True)
    key("A")
    run("backup", archive)
    journal = temp / "restored"
    journal.mkdir()
    key("B")
    run("init", host, port)
    run("restore", archive, fail=True)
    run("restore", archive, "--key-stdin", data="A"*64, fail=True)
    journal = temp / "fresh"
    (journal / "config").mkdir(parents=True)
    run("init", host, port)
    config = journal / "config/journal.json"
    run("restore", archive, "--key-stdin", data="B"*64, fail=True)
    assert not config.exists() or not json.loads(config.read_text()).get("backup", {}).get("recovery_key")
    run("restore", archive, "--key-stdin", data=" ".join(["AAAA"]*16))
    backup = json.loads(config.read_text())["backup"]
    assert backup["recovery_key"] == "A"*64 and backup["confirmed_recovery_key"]
    run("restore", archive, fail=True)
    assert (journal / "pds/live/control.json").read_bytes() == metadata.read_bytes()
    serve()
    print("native helper, invite, single writer, journal key binding, cold restore and restart passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        exercise(Path(sys.argv[1]).resolve(), Path(tmp))

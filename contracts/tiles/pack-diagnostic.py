# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Run with the path to web-tiles-skill's tile-kit.py as the only argument."""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory() as work:
    src = Path(work) / "diagnostic"
    shutil.copytree(root / "diagnostic", src)
    shutil.copyfile(root / "client/solstone-tile.js", src / "lib/solstone-tile.js")
    subprocess.run(
        [
            sys.executable,
            sys.argv[1],
            "pack",
            str(src),
            "--profile",
            "locked",
            "--strict",
            "--force",
            "-o",
            str(root / "journal-diagnostics.tile"),
        ],
        check=True,
    )

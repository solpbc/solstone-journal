# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Run with web-tiles-skill's tile-kit.py. Only the public address is used for Minesweeper."""

import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path(__file__).resolve().parent
for name in ("people", "body", "places", "photos", "gib"):
    with tempfile.TemporaryDirectory() as work:
        src = Path(work) / name
        shutil.copytree(root / name, src)
        for shared in ("view.js", "style.css"):
            shutil.copyfile(root / shared, src / shared)
        (src / "lib").mkdir()
        client = "solstone-tile.js"
        shutil.copyfile(root.parent / "client" / client, src / "lib" / client)
        output = str(root / (name + ".tile"))
        profile = ["--profile", "locked", "--strict"]
        for args in (
            ["validate", str(src), *profile],
            ["pack", str(src), *profile, "--force", "-o", output],
            ["inspect", output, "--verify", "--json"],
        ):
            subprocess.run(
                [sys.executable, sys.argv[1], *args],
                check=True,
                stdout=subprocess.DEVNULL if args[0] == "inspect" else None,
            )

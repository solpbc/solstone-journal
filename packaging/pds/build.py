# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Build the pinned native helper on the desktop build host."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
ORIGIN = "https://tangled.org/ngerakines.me/atproto-crates"


def build(out, debug):
    revision = (HERE / "REVISION").read_text().strip()
    out = out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=out.parent) as tmp:
        src = Path(tmp)
        def git(*args):
            return subprocess.check_output(["git", "-c", "core.autocrlf=false", *args],
                                           cwd=src, text=True).strip()
        git("init", "-q")
        git("fetch", "--depth=1", os.environ.get("ATPROTO_BUILD_MIRROR", ORIGIN), revision)
        git("checkout", "-q", "--detach", "FETCH_HEAD")
        if git("rev-parse", "HEAD") != revision:
            raise RuntimeError("unexpected atproto source revision")
        digest = hashlib.sha256()
        for name in ("migrated-member.patch", "native.patch", "cutover.patch"):
            digest.update((HERE / name).read_bytes())
            git("apply", str(HERE / name))
        shutil.copytree(HERE / "sandbox", src / "crates/sandbox")
        shutil.copyfile(HERE / "journal.rs", src / "crates/atproto-pds/src/journal.rs")
        for source in [HERE / "journal.rs", *sorted((HERE / "sandbox").rglob("*"))]:
            if source.is_file():
                digest.update(source.read_bytes())
        target = out.parent / "pds-build"
        env = dict(os.environ, CARGO_TARGET_DIR=str(target),
                   BUILD_REV=f"{revision}.journal.{digest.hexdigest()}",
                   CARGO_PROFILE_DEV_STRIP="none",
                   CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_STRIP="none")
        # Use the desktop build toolchain, independent of the upstream checkout.
        toolchain = (HERE.parents[1] / "rust-toolchain.toml").read_text()
        env["RUSTUP_TOOLCHAIN"] = tomllib.loads(toolchain)["toolchain"]["channel"]
        subprocess.run(["cargo", "build", "--locked", "-p", "atproto-pds", "--bin", "pds",
                        "--features", "clap,smtp,hickory-dns", *([] if debug else ["--release"])],
                       check=True, cwd=src, env=env)
        suffix = ".exe" if os.name == "nt" else ""
        binary = target / ("debug" if debug else "release") / ("pds" + suffix)
        shutil.copy2(binary, out / ("solstone-pds" + suffix))
        shutil.copyfile(src / "LICENSE", out / "atproto-pds.LICENSE")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--debug", action="store_true")
    options = parser.parse_args()
    build(options.out, options.debug)

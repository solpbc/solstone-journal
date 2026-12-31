#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Run from a journal checkout with an app repository root as the argument."""

import argparse
import hashlib
from pathlib import Path
import subprocess

# Each crate with only the dependencies and features an app needs. In particular
# a transcript classifier needs neither the journal's timezone bundle nor its
# runtime.
CRATES = {
    "solstone-core-structured-exports": """jiff = { version = "1.0.0", default-features = false, features = ["alloc"] }
serde_json = { version = "1.0.150", features = ["float_roundtrip"] }
""",
    "solstone-core-ogg-opus": """thiserror = "2"
""",
    # Vendored beside solstone-core-ogg-opus, which it checks a clip with.
    "solstone-core-garmin-glow": """base64 = "0.22.1"
jiff = { version = "1.0.0", default-features = false, features = ["alloc"] }
serde = { version = "1.0.229", features = ["derive"] }
serde_json = { version = "1.0.150", features = ["float_roundtrip"] }
sha2 = "0.10.9"
solstone-core-ogg-opus = { version = "0.1.0", path = "../solstone-core-ogg-opus" }
""",
}
ROOT = Path(__file__).resolve().parents[1]


def git(*args: str) -> bytes:
    return subprocess.check_output(["git", *args], cwd=ROOT)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("desktop", type=Path)
    parser.add_argument("--rev", default="HEAD")
    parser.add_argument("--crate", choices=CRATES, default="solstone-core-structured-exports")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    crate = args.crate
    rev = git("rev-parse", "--verify", "--end-of-options", args.rev + "^{commit}").decode().strip()
    source = f"{rev}:core/crates/{crate}/src"
    files = {
        f"src/{name}": git("show", f"{source}/{name}")
        for name in git("ls-tree", "-r", "--name-only", source).decode().splitlines()
    }
    files["LICENSE"] = git("show", f"{rev}:LICENSE")
    files["Cargo.toml"] = f'''# From solpbc/solstone-journal {rev}
# Refresh with scripts/vendor-structured-exports.py in that checkout.
[package]
name = "{crate}"
version = "0.1.0"
edition = "2024"
rust-version = "1.95"
license = "AGPL-3.0-only"
publish = false
build = false

[dependencies]
{CRATES[crate]}'''.encode()
    dest = args.desktop / "vendor" / crate
    if not (args.desktop / "Makefile").is_file() or dest.is_symlink() or dest.parent.is_symlink():
        parser.error("expected a desktop checkout with a local vendor directory")
    for entry in dest.rglob("*"):
        if entry.is_symlink() or (entry.is_file() and entry.relative_to(dest).as_posix() not in files):
            parser.error(f"unexpected file, review before updating: {entry}")
    files["../" + crate + ".sha256"] = "".join(
        f"{hashlib.sha256(data).hexdigest()}  vendor/{crate}/{name}\n"
        for name, data in sorted(files.items())
    ).encode()
    for name, data in files.items():
        path = dest / name
        if path.is_symlink():
            parser.error(f"unexpected symlink: {path}")
        if args.check:
            if not path.is_file() or path.read_bytes() != data:
                parser.error(f"{path} differs from {rev}")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)


if __name__ == "__main__":
    main()

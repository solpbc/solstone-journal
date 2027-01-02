#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Refresh the Windows Rust dependency notices after `core/Cargo.lock` moves.

`produce::windows_cli::tests::committed_rust_notices_match_workspace_lock`
(`core/crates/solstone-core-distribution/src/produce/windows_cli.rs`) binds
`core/distribution/windows-rust-sources.json` to `population.source_sha256` --
a digest of the current lock's external (non-workspace) package set, not the
whole-lock digest, so a workspace-internal-only dependency edge cannot red it.
Any change to that external population -- an add, remove, or upgrade -- does
red it, until the index, and the ~99 MB `dependency_source_companion`
vendor-source archive it points at, are regenerated for the new lock. This
script does that regeneration for the one case where it is cheap and safe:
the external (non-workspace) dependency population is unchanged, so the
archive can be rebuilt by copying every vendored member across untouched and
substituting only `Cargo.lock` itself.

It handles further cases. The first is a **git-source pin move**, where
the set of external packages is unchanged by `(name, version)` and the rows
that differ are all `git+` sources. That is the shape of advancing a first-party
library tag. The moved rows may also change their resolved dependency edges,
but only when the independently recovered Windows notice closure remains
identical. It cannot be member-preserved -- the vendored bytes genuinely
change -- so this script performs the `cargo vendor` acquisition itself and
substitutes the members that actually moved. Added files are admitted only
when they sit under a moved package prefix (`vendor/<name>-<version>/`);
every other member must stay byte-for-byte unchanged, and removals still
refuse. Supply `--vendor-dir` to reuse a tree you already produced.

The second is a **workspace dependency-edge move**, where a workspace member
gains or loses a dependency on an already present, unchanged package. The archive holds
vendored EXTERNAL sources plus `Cargo.lock`, so that edge cannot change one
vendored byte when no external package moved -- and it cannot change a notice
when it does not move anything in or out of the Windows notice closure, which is
what the attestation is actually derived from. Both are required, and both are
checked rather than assumed.

The third is a **registry addition outside the Windows notice closure**: the
new lock adds checksummed registry packages, removes nothing, and leaves the
Windows notice closure (below) exactly as it was, so no Windows binary reaches
them and the NOTICES file cannot change. The additions are acquired by `cargo
vendor`, appended to the archive, and recorded as index rows outside the notice
population, with their licence texts referenced by crate archive member. Each
addition must declare a licence expression made only of permissive identifiers,
unless the operator reviews its licence and names it with
`--admit-licence-election NAME@VERSION`: a named addition outside the closure may
then declare a flat disjunction with one wholly permissive alternative, which the
named review elects and the refresh report records under `licence_elections`
(the worked case is blake3 1.8.7, `CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH
LLVM-exception`). Its NOTICES text still cannot change.

The fourth is a **reviewed registry addition inside the Windows notice
closure**. A package a Windows binary reaches changes what the payload must
reproduce, so it is never admitted on measurement alone: the operator names
each one with `--admit-closure-addition NAME@VERSION` after reviewing its
licence, and the closure must grow by exactly the named packages and nothing
else. A named package still has to be a checksummed registry addition with a
wholly permissive licence expression, or a flat disjunction (`A OR B`, no
parentheses, and no WITH except an alternative that is exactly `id WITH
LLVM-exception`, which is never itself elected) with one alternative made
only of permissive identifiers: the named review elects that alternative, and the refresh report
records it under `licence_elections`. It is vendored into the archive like an
addition outside the closure, recorded as a notice population row, and its
licence texts are added to the NOTICES file and indexed by byte range. The texts
come from the crate archive; a crate that publishes none gets them from its
upstream repository at the revision its `.cargo_vcs_info.json` records, each
text checked against the git blob id that revision lists. In both places a
REUSE `LICENSES/` directory counts. A crate with neither refuses. Licence terms the crate's own texts do not cover -- a vendored
prebuilt binary under someone else's licence, for one -- are outside this
script's view, and the named review has to account for them separately.

An unchanged registry package newly reached by a shipped feature can instead
be named with `--admit-closure-promotion NAME@VERSION`. The prior acquired
source bytes stay unchanged; its licence texts are verified against that
companion and added to NOTICES. Unnamed gains still refuse. Naming a
promotion is a licence review just as naming an in-closure addition is: a
promotion may declare a flat disjunction with one wholly permissive
alternative, which the named review elects and the refresh report records under
`licence_elections` (the worked case is blake3 1.8.7, `CC0-1.0 OR Apache-2.0 OR
Apache-2.0 WITH LLVM-exception`, entering the closure with `social-memory-dev`).
Cargo metadata always includes the canonical shipped-core-features list.
A reviewed promotion that declares an Apache-2.0 option but publishes no text
can name `--admit-standard-apache-text NAME@VERSION`. This acquires the
canonical Apache text at its reviewed digest; it cannot replace an existing
crate notice or select a licence the package does not declare. An admitted
in-closure addition can be named the same way, and for that one the upstream
lookup above has to find no text either (the worked case is io_tee 0.1.1).
A reviewed promotion that is its authors' own source, declares exactly one
permissive licence, and publishes no text in its crate archive or upstream at
the shipped revision can instead name `--admit-canonical-licence-text
NAME@VERSION`. The script proves the absence with the upstream lookup above
and uses the canonical text it holds for that licence (MIT only, for now),
changing only the copyright line. That line is the one the authors state,
given after review with `--canonical-copyright NAME@VERSION SOURCE LINE`, or,
when `--canonical-copyright-none NAME@VERSION` says they state none,
`Copyright (c) the <name> authors (<repository>)` built from the manifest's
`repository`. One of the two is required. The index records the line and its
source.
A compound or non-permissive licence, a text found anywhere, or a prebuilt
binary or vendored directory in the archive refuses.

The fifth is a **checksummed registry removal**: the new lock drops registry
packages and adds or re-pins nothing. Every surviving vendored member is
copied across byte for byte, the removed packages' `vendor/<name>-<version>/`
members and index rows are dropped, and `Cargo.lock` is substituted. A removed
package outside the Windows notice closure needs no review. One inside it
leaves the closure only by name, with `--admit-closure-removal NAME@VERSION`,
and only while every notice text stays referenced by a surviving package or
path dependency, so the NOTICES file stays byte-identical, unless a text the
removal orphans is named with `--admit-notice-text-removal SHA256`: then that
text, and only that, leaves NOTICES and its index span, and no text is added.
A surviving package that leaves the closure still refuses, unless it is named
with `--admit-closure-departure NAME@VERSION`: an unchanged checksummed
registry package the lock keeps, which the removal takes out of Windows reach.
Its row stays in the index outside the notice population, and a text only it
referenced leaves NOTICES only when named as above.

A removal may ride with a **git pin move**. Each half is proven as if it were
alone: the moved packages are re-vendored as in the first case, with the
removed packages' members left out of that member comparison and then dropped,
and every removal check above still applies. The script does not prove that
the move caused the removal (the worked case is spl-rust v0.12.0 leaving the
p256 0.13 family). An existing or new workspace crate's edge to the moved
package compares as an edge to the same package.

A removal may also ride with **reviewed in-closure additions**, the shape of
replacing one dependency family with another (the worked case is chrono and
chrono-tz giving way to jiff 1.0). It is considered only when the operator
names both halves, at least one `--admit-closure-addition` and at least one
`--admit-closure-removal`, and only when no crate name is both added and
removed, so an upgrade can never pass as a removal plus an addition. Each half
is then proven as if it were alone: the removals by every removal check above,
the additions by every addition check in the fourth case, and the closure must
gain exactly the named additions and lose exactly the named removals and
departures.

A package that we changed, under `core/vendor`, has no `source` in the lock, so
none of the above sees one that Windows newly reaches. Both a refresh and
`--check-closure` refuse it until the index has a `path_dependencies` row for it,
which a refresh adds when it's named (`--admit-path-dependency-addition`, below).

The sixth is a **licence-identical crates.io upgrade**. Each removed version
must pair with one newer version of the same crate, with lock checksums on
both sides. Only the upgraded .crate archives are acquired; every other
vendored member is copied unchanged. The declared permissive expression,
licence/notice files and indexed notice texts must all remain identical,
and rendering the NOTICES must reproduce its bytes. No closure promotion or
removal, git pin move, or other external removal may accompany it.
An unchanged `WITH LLVM-exception` is admitted on this upgrade path. On the
additions paths it is read only as a non-elected alternative of a flat
disjunction a named review elects from (`--admit-closure-addition`,
`--admit-licence-election`). Changed texts or expressions still require
acquisition and licence review.
An upgrade that removes notice-bearing source files may name each reviewed
member with `--admit-removed-notice-source NAME@VERSION:MEMBER`, using the new
version. The member must be indexed in the prior acquired source and absent
from the new crate, and none of its indexed texts may survive elsewhere in
that crate. Retained licence texts, headers and copyright statements remain
checked. Only texts left unreferenced by every noticed package leave NOTICES.

An upgrade may ride with **registry additions**, the shape of an upgraded
crate pulling in new dependencies (the worked case is zip 9.0.5 to 9.9.0
bringing constant_time_eq and zeroize_derive). Each upgraded crate name must
still pair exactly one removed version with exactly one added one; every other
added row is an addition, a new version beside a surviving older one included,
and no addition may share a removed crate's name. Each half is then proven as
if it were alone: the upgrades by every upgrade check above, the additions by
every addition check in the third and fourth cases, and the closure, with each
upgraded version compared as its predecessor, must grow by exactly the named
additions. NOTICES moves only as each half would move it alone: the upgraded
packages' texts stay identical, and only the named additions' texts join it.

The same shapes may come with a **new workspace crate**, such as a new Windows
inventory binary root. It is admitted only when `core/Cargo.toml` declares it
as a workspace member or exclude, and when every dependency edge it records
names a workspace crate, an unchanged external package, or a package this lock
adds. What it brings into Windows reach is the notice-closure check's to decide.
A changed third-party copy under `core/vendor/` that Windows has no row for
(`VENDORED_OUTSIDE_WINDOWS`) is admitted the same way, while its tree is the one
its `ORIGIN.toml` records. Once a Windows binary reaches it, both the refresh
and `--check-closure` refuse until it has a row of its own.

It refuses -- loudly, with the reason -- rather than proceed, when:
  * the external package population upgraded a package outside the
    licence-identical crates.io shape above; lost one that is not a checksummed registry package, or lost
    one alongside a promotion, or alongside an addition without the reviewed
    mixed-move names above; or added one that
    is not a checksummed registry package, that reaches the Windows notice
    closure without being named for admission, or whose licence expression is
    not wholly permissive. That is a real
    dependency change and needs licence review, not a mechanical refresh.
  * a package named for addition is not an addition in this lock, or does not
    reach the Windows notice closure. A stale review is not a review.
  * an external row changed source and either side is not a `git+` source.
  * the **Windows notice closure** changed -- the non-dev reach of the Windows
    inventory binary roots -- other than by gaining named additions or
    losing named removals and named departures. That is
    the set the notices are derived from, so a graph difference that moves it
    needs a fresh acquisition. A graph difference that leaves it untouched does
    not, and is admitted.
  * a workspace member changed by more than its own version or its
    dependency edges to existing, unchanged packages, or a workspace crate was
    added that `core/Cargo.toml` does not declare.
  * a re-vendored package's licence text changed. Outside the named additions,
    text removals and reviewed absent notice sources above, the notices file is an input here, not an
    output; a changed licence needs the notices regenerated, which this script
    deliberately does not do.
  * a git pin move removed vendored files (other than the members of registry
    packages the lock removes alongside it), or added files outside the moved
    package prefix. Additions inside that prefix are the shape of a first-party
    crate growing source; anything else is not a pin move this script will
    attest.

A **vendored path-dependency tree change** (the worked case is a fix under
`core/vendor/velopack/`) is carried only when named with
`--admit-path-dependency-tree NAME@VERSION`. The archive's
`path-dependencies/<name>/` members become the checkout's tree file for file,
the index row's `patched_tree_sha256` and its `path_dependency_trees` entry move
to the new tree digest, and the companion's name gains that digest's first 12
characters. Its licence members must stay byte-identical, its manifest must
keep its name and version, and its own `ORIGIN.toml` must record the new
digest as `patched_tree_sha256`; nothing else in the archive, the index or NOTICES
moves for it. An unnamed tree change refuses, and so does a named tree that
did not change. Every tracked path dependency's tree in `--prior-archive` is
also verified against its committed `patched_tree_sha256` even when the checkout
is unchanged, so a hand-edited index cannot silently carry stale archive bytes.

A **vendored path dependency that Windows newly reaches** (the worked case is
`core/vendor/hayro-syntax`) is added when named with
`--admit-path-dependency-addition NAME@VERSION`, which is its licence review. Its
licence expression must be wholly permissive, its tree must hold the texts, and
its `ORIGIN.toml` must record the tree's own digest. The refresh adds the index
row and the tree digest, the texts to NOTICES, and the tree to the archive, whose
name gains the digest's first 12 characters. An unnamed one refuses, and so does a
name that Windows doesn't reach or that has its row already.

On success it writes the new archive plus a small report to `--out`, and
rewrites `core/distribution/windows-rust-sources.json` in place (and
`core/distribution/windows-rust-NOTICES.txt`, when a named addition brings new
licence texts or a named text removal takes one out). It also
embeds the resolved dependency graph it verified into the new archive as
`resolved-dependency-graph.json`, so the *next* refresh can read it straight
back out instead of depending on a `cargo metadata` capture kept somewhere
outside this repo. `--prior-metadata` exists only to bootstrap an archive
whose embedded graph is missing or not in the shape this script writes.

Usage:
    python3 scripts/refresh_windows_rust_notices.py \\
        --prior-archive /path/to/windows-rust-dependencies-<oldhash>.tar.gz \\
        [--prior-metadata /path/to/old-cargo-metadata.json] \\
        [--admit-closure-addition NAME@VERSION ...] \\
        [--admit-closure-promotion NAME@VERSION ...] \\
        [--admit-canonical-licence-text NAME@VERSION ...] \\
        [--canonical-copyright NAME@VERSION SOURCE LINE ...] \\
        [--canonical-copyright-none NAME@VERSION ...] \\
        [--admit-closure-removal NAME@VERSION ...] \\
        [--admit-closure-departure NAME@VERSION ...] \\
        [--admit-notice-text-removal SHA256 ...] \\
        [--admit-removed-notice-source NAME@VERSION:MEMBER ...] \\
        [--admit-path-dependency-tree NAME@VERSION ...] \\
        [--admit-path-dependency-addition NAME@VERSION ...] \\
        [--out /path/to/output/dir]
"""

from __future__ import annotations

import argparse
import copy
import datetime
import gzip
import hashlib
import io
import json
import re
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import urllib.error
import urllib.parse
import urllib.request
from collections.abc import Iterable
from pathlib import Path, PurePosixPath
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
FILTER_PLATFORM = "x86_64-pc-windows-msvc"
GRAPH_MEMBER_NAME = "resolved-dependency-graph.json"
INDEX_RELATIVE_PATH = "core/distribution/windows-rust-sources.json"
NOTICES_RELATIVE_PATH = "core/distribution/windows-rust-NOTICES.txt"
LOCK_RELATIVE_PATH = "core/Cargo.lock"
INVENTORY_RELATIVE_PATH = "core/distribution/inventory.toml"
# This binary has its own Cargo lock and per-bundle notice profile.
SCREEN_OCR_PACKAGE = "solstone-screen-ocr-helper"

# Operator-internal fragments that must never end up in a file this repo
# carries: no internal office/session paths on public surface. Structural
# patterns, not a specific incident's names. Plain substrings only for
# path/host fragments that cannot collide with a real crate name; an internal
# work-item id (e.g. `req_` followed by an 8-character alphanumeric token)
# needs a word-boundaried regex instead, because a bare "req-" substring match
# is a false positive against real crates (e.g. `ureq`, `ureq-proto`).
FORBIDDEN_PATH_FRAGMENTS = (
    "/home/",
    "/var/tmp/",
    "/data/vartmp/",
    "sol-winbuild",
    "fedora.local",
    "suze.local",
)
FORBIDDEN_ID_PATTERN = re.compile(rb"(?<![a-z0-9])req[_-][a-z0-9]{4,}")


# Packages under core/vendor whose own licence asks for nothing to go with a
# binary (WTFPL), so the index needs no row for them.
PATH_DEPENDENCIES_WITHOUT_NOTICE = frozenset({"ffmpeg-sys-next"})


class RefreshError(Exception):
    """A clear, actionable refusal -- never a bare assert with no message."""


class NoUpstreamLicenceText(RefreshError):
    """The upstream lookup found no licence text; carries what it searched."""

    def __init__(self, message: str, revision: str, paths: list[str]) -> None:
        super().__init__(message)
        self.revision = revision
        self.paths = paths


def sha256_file(path: Path) -> str:
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def external_population_sha256(external: list[dict[str, Any]]) -> str:
    """The digest `population.source_sha256` binds to: every external
    (non-workspace) `[[package]]` row, identified the same way the committed
    index identifies its own rows (`name@version (source)`), sorted and
    hashed. Must match `windows_cli.rs`'s `external_population_sha256`
    exactly -- same identity string, same sort, same join. Path-patched
    Velopack is absent from this digest on purpose; the no-source check
    accounts for it.
    """
    identities = sorted(f"{p['name']}@{p['version']} ({p['source']})" for p in external)
    return sha256_bytes("\n".join(identities).encode())


def load_index(repo: Path) -> dict[str, Any]:
    return json.loads((repo / INDEX_RELATIVE_PATH).read_bytes())


def shipped_feature_arguments(repo: Path) -> list[str]:
    features = (repo / "core/distribution/shipped-core-features.txt").read_text()
    return [
        argument
        for line in features.splitlines()
        if (feature := line.split("#", 1)[0].strip())
        for argument in ("--features", f"solstone-core/{feature}")
    ]


def query_cargo_metadata(repo: Path) -> dict[str, Any]:
    result = subprocess.run(
        [
            "cargo",
            "metadata",
            "--manifest-path",
            str(repo / "core/Cargo.toml"),
            "--locked",
            "--offline",
            "--format-version",
            "1",
            "--filter-platform",
            FILTER_PLATFORM,
            *shipped_feature_arguments(repo),
        ],
        capture_output=True,
        check=False,
    )
    if result.returncode != 0:
        raise RefreshError(
            "cargo metadata failed against the current lock (exit "
            f"{result.returncode}): {result.stderr.decode(errors='replace').strip()}\n"
            "repair: run 'cargo fetch --locked --manifest-path core/Cargo.toml' "
            "once in this checkout (the offline resolve needs every crate in "
            "the lockfile cached, including ones that never build here), then retry."
        )
    return json.loads(result.stdout)


def normalize_source(source: str) -> str:
    """Drop a git source's locator so two revisions of one dependency compare
    equal.

    The graph and population controls exist to prove that no dependency or
    feature MOVED. A git pin advancing is exactly the change this script is
    allowed to carry, so the revision is the one component those controls must
    not key on -- everything else about the row still has to match.
    """
    if not source.startswith("git+"):
        return source
    return source.split("#", 1)[0].split("?", 1)[0]


def normalize_identity(identity: str) -> str:
    """`name@version (source)` with a git source's locator dropped."""
    head, _, source = identity.partition(" (")
    if not source.endswith(")"):
        return identity
    return f"{head} ({normalize_source(source[:-1])})"


def git_source_revision(source: str) -> str:
    """The 40-character commit a git source resolves to."""
    _, _, revision = source.partition("#")
    if not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise RefreshError(f"git source has no resolved revision: {source!r}")
    return revision


def split_registry_removals(
    old_external: list[dict[str, Any]],
    new_external: list[dict[str, Any]],
    new_workspace_names: frozenset[str] = frozenset(),
    allow_additions: bool = False,
) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    """Return `(surviving_old_rows, removed_rows)` for a removal-only lock move.

    `allow_additions` is set only for a reviewed move that names both its
    in-closure additions and its in-closure removals: the removals are then
    split off even though the lock also adds packages, and the additions go on
    to `classify_external_delta` and the closure check like any other.

    Removals are split off only when the new lock adds no `(name, version)`
    and every removed row is a checksummed registry package whose name does not
    reappear as a no-source package (a re-source, not a removal). Anything else
    returns no removals, so `classify_external_delta` still sees -- and
    refuses -- the whole delta: an upgrade reads as a removal plus an addition,
    and a mixed shape is not one this script can prove.
    """
    new_ids = {(p["name"], p["version"]) for p in new_external}
    old_ids = {(p["name"], p["version"]) for p in old_external}
    removed = [p for p in old_external if (p["name"], p["version"]) not in new_ids]
    if not removed or (new_ids - old_ids and not allow_additions) or any(
        not p.get("source", "").startswith("registry+")
        or not p.get("checksum")
        or p["name"] in new_workspace_names
        for p in removed
    ):
        return old_external, []
    surviving = [p for p in old_external if (p["name"], p["version"]) in new_ids]
    return surviving, sorted(removed, key=lambda p: (p["name"], p["version"]))


def split_registry_upgrades(
    old: list[dict[str, Any]], new: list[dict[str, Any]],
    allow_disjoint: bool = False,
) -> list[tuple[dict[str, Any], dict[str, Any]]]:
    """Pair the crates.io upgrades in a delta; leave other shapes to the old checks.

    Every removed version must pair with exactly one added version of the same
    crate. An added row whose crate name nothing removed is a registry
    addition, not half of an upgrade (a new version beside a surviving older
    one included): it is not paired, and stays in the delta for the addition
    checks. A removal with no added counterpart, or a removed name added more
    than once, still refuses here, so a removal cannot ride with an upgrade.

    With `allow_disjoint` (a reviewed move naming both its in-closure additions
    and removals), a delta whose added and removed crate names share no name
    is not an upgrade at all: it returns no pairs and is left to the removal
    and addition checks. A shared name beside an unshared one still refuses
    here, so an upgrade can never pass as a removal plus an addition."""
    key = lambda row: (row["name"], row["version"])
    before = {key(row): row for row in old}
    after = {key(row): row for row in new}
    if len(before) != len(old) or len(after) != len(new):
        raise RefreshError("duplicate external name/version; cannot pair registry upgrades")
    removed = [before[k] for k in before.keys() - after.keys()]
    added = [after[k] for k in after.keys() - before.keys()]
    if not removed or not added:
        return []
    names = {row["name"] for row in removed}
    added_names = [row["name"] for row in added]
    if allow_disjoint and not names & set(added_names):
        return []
    if (len(names) != len(removed) or any(added_names.count(name) != 1 for name in names)
            or allow_disjoint and not set(added_names) <= names):
        raise RefreshError("registry upgrades cannot mix removals or ambiguous version pairs")
    pairs = []
    for left in sorted(removed, key=key):
        right = next(row for row in added if row["name"] == left["name"])
        for row in (left, right):
            if (row.get("source") != "registry+https://github.com/rust-lang/crates.io-index"
                    or not re.fullmatch(r"[0-9a-f]{64}", row.get("checksum", ""))):
                raise RefreshError("registry upgrades require checksummed crates.io sources on both sides")
            if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", row["version"]):
                raise RefreshError("registry upgrades require stable numeric versions")
        if tuple(map(int, right["version"].split("."))) <= tuple(map(int, left["version"].split("."))):
            raise RefreshError("registry upgrade must increase the version")
        pairs.append((left, right))
    return pairs


def replace_graph_identities(graph: dict[str, Any], replacements: dict[str, str]) -> dict[str, Any]:
    """Compare reach with paired versions treated as the same package."""
    result = {}
    for key, node in graph.items():
        result[replacements.get(key, key)] = {
            **node,
            "deps": [{**dep, "pkg": replacements.get(dep["pkg"], dep["pkg"])}
                     for dep in node["deps"]],
        }
    return result


def classify_external_delta(
    old_external: list[dict[str, Any]], new_external: list[dict[str, Any]]
) -> tuple[list[tuple[dict[str, Any], dict[str, Any]]], list[dict[str, Any]]]:
    """Return the `(old_row, new_row)` pairs a git pin move explains, and the
    registry packages the new lock adds.

    An added package is admitted here only as a candidate: the caller refuses
    it unless it stays outside the Windows notice closure (so no notice text
    can change) and carries a permissive licence expression. A removal, an
    upgrade (which reads as a removal plus an add) or an added git dependency
    still refuses; a removal-only delta is split off by the caller first
    (`split_registry_removals`). Empty results mean the population is
    identical and the cheap member-preserving path applies unchanged.

    This script still refuses a zip 2.4.2/8.6.0 → 9.0.3 upgrade and Velopack
    leaving the registry source. That regeneration is caller work. No rewrite
    mode.
    """
    old_by_id = {(p["name"], p["version"]): p for p in old_external}
    new_by_id = {(p["name"], p["version"]): p for p in new_external}
    if len(old_by_id) != len(old_external) or len(new_by_id) != len(new_external):
        raise RefreshError(
            "the lock has two external rows sharing one name and version; "
            "this script cannot tell them apart -- scope this as engineering work"
        )
    added_ids = sorted(set(new_by_id) - set(old_by_id))
    removed = sorted(set(old_by_id) - set(new_by_id))
    if removed:
        raise RefreshError(
            "the external (non-workspace) package population changed -- a "
            f"removed or upgraded dependency (added={added_ids} "
            f"removed={removed}). That is a real dependency change and needs "
            "licence review, not a mechanical refresh."
        )
    added = [new_by_id[identity] for identity in added_ids]
    for row in added:
        if not row.get("source", "").startswith("registry+") or not row.get("checksum"):
            raise RefreshError(
                f"added package {row['name']} {row['version']} is not a checksummed "
                "registry package; this script only admits registry additions"
            )
    moved = []
    for identity, old_row in old_by_id.items():
        new_row = new_by_id[identity]
        if old_row == new_row:
            continue
        old_source = old_row.get("source", "")
        new_source = new_row.get("source", "")
        edges_only = {
            field
            for field in set(old_row) | set(new_row)
            if old_row.get(field) != new_row.get(field)
        } == {"dependencies"}
        if edges_only and old_source.startswith(("registry+", "git+")):
            # Same source, pin and checksum, so the vendored bytes cannot differ; a
            # feature elsewhere in the workspace only re-resolved this package's
            # edges. Whether that moves anything into or out of Windows reach
            # is the notice-closure check's to decide, after this.
            continue
        if not (old_source.startswith("git+") and new_source.startswith("git+")):
            raise RefreshError(
                f"external package {identity[0]} {identity[1]} changed "
                f"{sorted(field for field in set(old_row) | set(new_row) if old_row.get(field) != new_row.get(field))} "
                "and is not a git dependency on both sides. A member-preserving refresh "
                "cannot attest to vendor bytes nobody produced, and this script only "
                "re-vendors git pin moves."
            )
        if normalize_source(old_source) != normalize_source(new_source):
            raise RefreshError(
                f"git dependency {identity[0]} moved repository "
                f"({normalize_source(old_source)} -> {normalize_source(new_source)}); "
                "that is a re-source, not a pin move"
            )
        differing = {
            field
            for field in set(old_row) | set(new_row)
            if old_row.get(field) != new_row.get(field)
        }
        if "source" not in differing or not differing <= {"source", "dependencies"}:
            raise RefreshError(
                f"git dependency {identity[0]} changed beyond its source and resolved dependency edges "
                f"({sorted(differing)}); refusing rather than guess what moved"
            )
        moved.append((old_row, new_row))
    return moved, added


def run_cargo_vendor(repo: Path, destination: Path) -> None:
    """Acquire the vendor tree for the current lock.

    This is the acquisition the member-preserving path cannot do. `--locked`
    makes it refuse rather than quietly resolve something else.
    """
    result = subprocess.run(
        [
            "cargo",
            "vendor",
            "--locked",
            "--versioned-dirs",
            "--manifest-path",
            str(repo / "core/Cargo.toml"),
            str(destination),
        ],
        capture_output=True,
        check=False,
    )
    if result.returncode != 0:
        raise RefreshError(
            "cargo vendor failed against the current lock (exit "
            f"{result.returncode}): {result.stderr.decode(errors='replace').strip()}\n"
            "This step needs network egress to fetch the moved dependency's "
            "sources. If this session has no venue for that, stop here and say "
            "so rather than improvising one."
        )


def normalize_graph(meta: dict[str, Any]) -> dict[str, Any]:
    """The resolved dependency/feature graph, keyed by identity rather than
    by cargo metadata's checkout-path-bearing package id -- two checkouts of
    the same lock normalize identically even though their ids differ."""
    packages = {p["id"]: p for p in meta["packages"]}

    def key(pkg_id: str) -> str:
        p = packages[pkg_id]
        if p["source"]:
            return f"{p['name']}@{p['version']} ({normalize_source(p['source'])})"
        return f"workspace:{p['name']}"

    normalized: dict[str, Any] = {}
    for node in meta["resolve"]["nodes"]:
        deps = [
            {"name": d["name"], "pkg": key(d["pkg"]), "dep_kinds": d["dep_kinds"]}
            for d in node["deps"]
        ]
        normalized[key(node["id"])] = {
            "features": sorted(node["features"]),
            "deps": sorted(deps, key=lambda d: (d["name"], d["pkg"])),
        }
    return normalized


def renormalize_graph_keys(graph: dict[str, Any]) -> dict[str, Any]:
    """Re-key a graph produced before git locators were stripped.

    An archive written by an earlier run carries the full `?tag=...#sha` in every
    key, so comparing it against a freshly normalized graph would report a change
    on every git pin move -- which is exactly the case this path exists to carry.
    Applied to both sides, the comparison still proves what it is for: that no
    dependency edge or feature moved.
    """
    return {
        normalize_identity(key): {
            "features": node["features"],
            "deps": sorted(
                (
                    {
                        "name": dep["name"],
                        "pkg": normalize_identity(dep["pkg"]),
                        "dep_kinds": dep["dep_kinds"],
                    }
                    for dep in node["deps"]
                ),
                key=lambda dep: (dep["name"], dep["pkg"]),
            ),
        }
        for key, node in graph.items()
    }


def load_prior_graph(
    prior_archive: Path, prior_metadata: Path | None
) -> dict[str, Any]:
    with tarfile.open(prior_archive, "r:gz") as tar:
        try:
            member = tar.getmember(GRAPH_MEMBER_NAME)
        except KeyError:
            member = None
        if member is not None:
            payload = json.loads(tar.extractfile(member).read())
            if "graph" in payload:
                return renormalize_graph_keys(payload["graph"])
            if prior_metadata is None:
                raise RefreshError(
                    f"--prior-archive carries a '{GRAPH_MEMBER_NAME}' member that "
                    "is not in the shape this script writes (no 'graph' key), and "
                    "no --prior-metadata was supplied. Supply --prior-metadata "
                    "pointing at the 'cargo metadata' JSON for the prior lock."
                )
            recovered = renormalize_graph_keys(
                normalize_graph(json.loads(prior_metadata.read_bytes()))
            )
            if recovered != renormalize_graph_keys(payload):
                raise RefreshError(
                    "--prior-metadata does not reproduce the graph embedded in "
                    "--prior-archive; refusing to compare against either"
                )
            return recovered
    if prior_metadata is None:
        raise RefreshError(
            f"--prior-archive has no embedded '{GRAPH_MEMBER_NAME}' member (it "
            "predates this tool) and no --prior-metadata was supplied. Without "
            "one of the two, the resolved dependency/feature graph cannot be "
            "compared, and a refresh cannot prove itself version-only. Supply "
            "--prior-metadata pointing at the 'cargo metadata' JSON captured "
            "when --prior-archive was produced."
        )
    return renormalize_graph_keys(
        normalize_graph(json.loads(prior_metadata.read_bytes()))
    )


def windows_roots(repo: Path) -> list[str]:
    inventory = tomllib.loads((repo / INVENTORY_RELATIVE_PATH).read_text())
    return sorted(
        {
            e["package"]
            for e in inventory["entry"]
            if e["kind"] == "bin" and "windows-x86_64" in e.get("targets", [])
            and e["package"] != SCREEN_OCR_PACKAGE
        }
    )


def reached_packages(meta: dict[str, Any], roots: list[str]) -> list[dict[str, Any]]:
    """Every package that what ships for Windows is built from, ours included."""
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    pending = [
        p["id"] for p in packages.values() if not p["source"] and p["name"] in roots
    ]
    if len(pending) != len(roots):
        raise RefreshError(
            f"expected one workspace package per Windows inventory root {roots}, "
            f"found {len(pending)} in cargo metadata"
        )
    seen: set[str] = set()
    while pending:
        pkg_id = pending.pop()
        if pkg_id in seen:
            continue
        seen.add(pkg_id)
        for dep in nodes[pkg_id]["deps"]:
            if any(kind["kind"] != "dev" for kind in dep["dep_kinds"]):
                pending.append(dep["pkg"])
    return [packages[pkg_id] for pkg_id in seen]


def selected_external_identities(meta: dict[str, Any], roots: list[str]) -> set[str]:
    return {
        f"{package['name']}@{package['version']} ({package['source']})"
        for package in reached_packages(meta, roots)
        if package["source"]
    }


def unlisted_path_dependencies(
    meta: dict[str, Any], roots: list[str], owned: frozenset[str], index: dict[str, Any]
) -> dict[str, str]:
    """The changed packages that Windows reaches and the index has no row for, and
    the manifest that each is built from.

    A package that we changed has no `source` in the lock, like one of our own, so
    neither the population digest nor the notice closure sees it. The roots are
    what we ship ourselves.
    """
    known = owned | set(roots) | PATH_DEPENDENCIES_WITHOUT_NOTICE
    listed = {
        (row.get("name"), row.get("version"))
        for row in index.get("path_dependencies", [])
        if row.get("windows_notice_population") is True
    }
    return dict(sorted(
        (f"{package['name']}@{package['version']}", package.get("manifest_path", ""))
        for package in reached_packages(meta, roots)
        if not package["source"]
        and package["name"] not in known
        and (package["name"], package["version"]) not in listed
    ))


def unlisted_message(unlisted: Iterable[str]) -> str:
    return (
        f"Windows reaches changed package(s) {sorted(unlisted)} that the index has no "
        "path_dependencies row for, so they would ship without their licence. Review each "
        "licence, then refresh with --admit-path-dependency-addition NAME@VERSION."
    )


def selected_from_graph(graph: dict[str, Any], roots: list[str]) -> set[str]:
    """The Windows notice closure, computed over a NORMALIZED graph.

    `selected_external_identities` answers the same question from live cargo
    metadata. This answers it from a graph recovered out of a prior archive, so
    the two eras can be compared at all. Same walk, same non-dev filter, same
    external-only result -- expressed in normalized keys, which is what a
    normalized graph has.
    """
    missing = [root for root in roots if f"workspace:{root}" not in graph]
    if missing:
        raise RefreshError(
            f"Windows inventory roots absent from the recovered graph: {missing}"
        )
    pending = [f"workspace:{root}" for root in roots]
    seen: set[str] = set()
    while pending:
        key = pending.pop()
        if key in seen:
            continue
        seen.add(key)
        for dep in graph[key]["deps"]:
            if any(kind["kind"] != "dev" for kind in dep["dep_kinds"]):
                pending.append(dep["pkg"])
    return {key for key in seen if not key.startswith("workspace:")}


def _resolve_lock_dependency(token: str, packages: list[dict[str, Any]]) -> tuple[str, str, str] | None:
    """Resolve Cargo.lock's short or qualified edge without guessing between versions."""
    matches = set()
    for package in packages:
        name, version, source = package["name"], package["version"], package.get("source", "")
        forms = {name, f"{name} {version}"}
        if source:
            forms.add(f"{name} {version} ({source})")
        if token in forms:
            matches.add((name, version, source))
    return next(iter(matches)) if len(matches) == 1 else None


def _workspace_existing_deps_only(
    left: dict[str, Any],
    right: dict[str, Any],
    old_lock: dict[str, Any],
    new_lock: dict[str, Any],
    external_unchanged: bool,
    added: frozenset[tuple[str, str, str]] = frozenset(),
    removed_workspace: frozenset[str] = frozenset(),
    added_workspace: frozenset[str] = frozenset(),
    removed_external: frozenset[tuple[str, str, str]] = frozenset(),
    moved_git: dict[tuple[str, str, str], tuple[str, str, str]] | None = None,
) -> bool:
    """Admit edges to unchanged packages, independent of unrelated pin moves.

    The complete external delta and Windows notice closure are checked by the
    caller; each moved edge still has to name the same source in both locks.
    An edge to a git package whose pin moved names the same package before and
    after (`moved_git`, old identity to new, as `classify_external_delta`
    proved it), so it is compared as one identity.
    """
    del external_unchanged
    left_rest, right_rest = dict(left), dict(right)
    left_deps = left_rest.pop("dependencies", None)
    right_deps = right_rest.pop("dependencies", None)
    if left_rest != right_rest or left_deps == right_deps:
        return False
    # Cargo qualifies an existing edge when another version of the same name
    # enters the lock. Resolve each token in the lock that actually contains it,
    # then compare identities; a newly ambiguous bare name must not be guessed.
    old_edges = {
        _resolve_lock_dependency(token, old_lock["package"])
        for token in left_deps or []
    }
    old_edges = {(moved_git or {}).get(edge, edge) for edge in old_edges}
    new_edges = {
        _resolve_lock_dependency(token, new_lock["package"])
        for token in right_deps or []
    }
    if None in old_edges or None in new_edges:
        return False
    for identity in old_edges ^ new_edges:
        old_row = next(
            (p for p in old_lock["package"] if
             (p["name"], p["version"], p.get("source", "")) == identity), None
        )
        new_row = next(
            (p for p in new_lock["package"] if
             (p["name"], p["version"], p.get("source", "")) == identity), None
        )
        if old_row is None and new_row is not None and identity in added:
            continue
        if identity in (moved_git or {}).values():
            continue
        if new_row is None and old_row is not None and not identity[2] and identity[0] in removed_workspace:
            continue
        if new_row is None and old_row is not None and identity in removed_external:
            continue
        if old_row is None and new_row is not None and not identity[2] and identity[0] in added_workspace:
            continue
        # Workspace version moves remain permitted even when an unrelated git
        # pin moved elsewhere in the lock. External identities require the
        # referenced package itself to retain its source and notice identity.
        if identity[2]:
            if (old_row is None or new_row is None
                    or old_row.get("checksum") != new_row.get("checksum")):
                return False
        elif not all(
            any(p["name"] == identity[0] and not p.get("source") for p in lock["package"])
            for lock in (old_lock, new_lock)
        ):
            return False
    return True


def declared_workspace_crates(repo: Path) -> frozenset[str]:
    """Workspace members and explicitly owned excluded evidence code.

    An arbitrary workspace exclusion does not establish first-party ownership.
    Keep this classification consistent with the Windows producer and the
    target-notice selector; unknown no-source packages remain unqualified.
    """
    workspace = tomllib.loads((repo / "core/Cargo.toml").read_text())["workspace"]
    names = set()
    for path in [*workspace.get("members", []), *[
        item for item in workspace.get("exclude", [])
        if item == "crates/solstone-core-service-legacy-evidence"
    ]]:
        manifest = repo / "core" / path / "Cargo.toml"
        names.add(tomllib.loads(manifest.read_text())["package"]["name"])
    return frozenset(names)


# Third-party crates kept in `core/vendor` as changed copies that a lock can add
# while Windows has no row for them. Cargo.lock gives them no source, like a crate
# of ours. `unlisted_path_dependencies` names one that a Windows binary reaches
# without a row. `hayro-syntax` has had its row since Windows began to ship it.
VENDORED_OUTSIDE_WINDOWS = frozenset({"hayro-syntax"})


def vendored_crates_outside_windows(repo: Path, lock: dict[str, Any]) -> frozenset[str]:
    """The `VENDORED_OUTSIDE_WINDOWS` crates in this lock, each one the copy
    that its own `ORIGIN.toml` records."""
    names = set()
    for row in lock["package"]:
        if row["name"] not in VENDORED_OUTSIDE_WINDOWS or row.get("source"):
            continue
        files = vendored_tree_files(repo / "core/vendor" / row["name"])
        package = tomllib.loads(files.get("Cargo.toml", b"").decode()).get("package", {})
        origin = tomllib.loads(files.get("ORIGIN.toml", b"").decode())
        if (
            (package.get("name"), package.get("version")) != (row["name"], row["version"])
            or origin.get("patched_tree_sha256") != vendored_tree_sha256(files)
        ):
            raise RefreshError(
                f"core/vendor/{row['name']} is not the {row['version']} tree its "
                "ORIGIN.toml records"
            )
        names.add(row["name"])
    return frozenset(names)


def _added_workspace_crate_edges_resolve(
    row: dict[str, Any],
    old_lock: dict[str, Any],
    new_lock: dict[str, Any],
    added: frozenset[tuple[str, str, str]],
    moved_git_new: frozenset[tuple[str, str, str]] = frozenset(),
) -> bool:
    """A new workspace crate records only its name, version and edges, and
    every edge names a workspace crate, an unchanged external package, a
    package this lock adds, or the new pin of a moved git package."""
    if set(row) - {"name", "version", "dependencies"}:
        return False
    for token in row.get("dependencies", []):
        new = _resolve_lock_dependency(token, new_lock["package"])
        if new is None:
            return False
        if not new[2] or new in added or new in moved_git_new:
            continue
        old_row = next(
            (p for p in old_lock["package"]
             if (p["name"], p["version"], p.get("source", "")) == new), None
        )
        new_row = next(
            p for p in new_lock["package"]
            if (p["name"], p["version"], p.get("source", "")) == new
        )
        if old_row is None or old_row.get("checksum") != new_row.get("checksum"):
            return False
    return True


def workspace_version_or_existing_dependency_edge_delta(
    old_lock: dict[str, Any],
    new_lock: dict[str, Any],
    external_unchanged: bool,
    added: frozenset[tuple[str, str, str]] = frozenset(),
    declared_workspace: frozenset[str] = frozenset(),
    removed: frozenset[tuple[str, str, str]] = frozenset(),
    moved_git: dict[tuple[str, str, str], tuple[str, str, str]] | None = None,
) -> list[str]:
    """Allow workspace versions or edges to existing packages only, plus new
    workspace crates `core/Cargo.toml` declares. An edge to a git package
    whose pin moved counts as an edge to the same package (`moved_git`).

    External edge changes require the referenced package to retain its source
    and checksum; workspace edges require unambiguous workspace resolution in
    both locks. The resulting
    Windows notice closure is checked separately before any archive or index is
    published.
    """
    old_by_name = {p["name"]: p for p in old_lock["package"] if not p.get("source")}
    new_by_name = {p["name"]: p for p in new_lock["package"] if not p.get("source")}
    added_workspace = sorted(set(new_by_name) - set(old_by_name))
    undeclared = [name for name in added_workspace if name not in declared_workspace]
    if undeclared:
        raise RefreshError(
            f"the workspace package set changed (a crate was added: {undeclared}) "
            "and core/Cargo.toml does not declare it as a workspace member or "
            "an explicitly owned exclusion; scope this as engineering work instead"
        )
    for name in added_workspace:
        if not _added_workspace_crate_edges_resolve(
            new_by_name[name], old_lock, new_lock, added,
            frozenset((moved_git or {}).values()),
        ):
            raise RefreshError(
                f"added workspace crate '{name}' records more than its version and "
                "dependency edges, or an edge that does not name a workspace "
                "crate, an unchanged external package or a package this lock "
                "adds; scope this as engineering work instead"
            )
    # A removed workspace crate can only take edges away; whether that moves
    # anything out of Windows reach is the notice-closure check's to decide.
    removed_workspace = frozenset(set(old_by_name) - set(new_by_name))
    delta = [f"removed:{name}" for name in sorted(removed_workspace)]
    delta += [f"added:{name}" for name in added_workspace]
    for name, old_pkg in old_by_name.items():
        if name in removed_workspace:
            continue
        new_pkg = new_by_name[name]
        if old_pkg == new_pkg:
            continue
        left, right = dict(old_pkg), dict(new_pkg)
        left.pop("version", None)
        right.pop("version", None)
        if left != right and not _workspace_existing_deps_only(
            left,
            right,
            old_lock,
            new_lock,
            external_unchanged,
            added,
            removed_workspace,
            frozenset(added_workspace),
            removed,
            moved_git,
        ):
            raise RefreshError(
                f"workspace package '{name}' changed beyond its version or "
                "resolved dependency edges to existing unchanged packages; "
                "scope this as engineering work instead"
            )
        delta.append(name)
    return delta


def require_explained_notice_closure(
    old_graph: dict[str, Any],
    new_graph: dict[str, Any],
    roots: list[str],
    added: frozenset[str] = frozenset(),
    admitted: frozenset[str] = frozenset(),
    added_workspace: frozenset[str] = frozenset(),
    promoted: frozenset[str] = frozenset(),
    removed: frozenset[str] = frozenset(),
    admitted_removals: frozenset[str] = frozenset(),
    departed: frozenset[str] = frozenset(),
) -> frozenset[str]:
    """Return what the Windows notice closure gained, once every gain is a
    registry addition or unchanged registry package named for admission.

    `added` and `admitted` are normalized identities: every registry package
    the lock adds, and the ones the operator named after licence review. A
    Windows inventory root the prior graph lacks is admitted only when it is a
    workspace crate this lock adds; the prior closure is then walked from the
    roots the prior graph has, and the new one from all of them.
    `promoted` names unchanged registry packages entering the closure, whose
    acquired licence texts will be verified against the prior companion.
    `removed` names every registry package the lock drops; the closure may
    lose only those, and only the ones named in `admitted_removals`.
    `departed` names unchanged registry packages the lock keeps that the
    operator reviewed leaving the closure; each must actually leave it.
    """
    missing = [
        root
        for root in roots
        if f"workspace:{root}" not in old_graph and root not in added_workspace
    ]
    if missing:
        raise RefreshError(
            f"Windows inventory roots absent from the recovered graph: {missing}"
        )
    before = selected_from_graph(
        old_graph, [root for root in roots if f"workspace:{root}" in old_graph]
    )
    after = selected_from_graph(new_graph, roots)
    gained = after - before
    lost = before - after
    if departed & removed:
        raise RefreshError(
            f"package(s) {sorted(departed & removed)} are named as leaving the closure "
            "but the lock removes them; name a removal with --admit-closure-removal"
        )
    unexplained = sorted((lost - removed - departed) | (gained - added - promoted))
    if unexplained:
        raise RefreshError(
            "the Windows notice closure changed beyond the packages this lock "
            f"adds ({unexplained}): a feature flag or dependency edge moved an "
            "existing package in or out of the Windows binary reach. Fresh "
            "acquisition required; refusing rather than publish an "
            "attestation for an unverified closure. Review unchanged registry gains "
            "and name each with --admit-closure-promotion NAME@VERSION."
        )
    unnamed = sorted(gained - admitted - promoted)
    if unnamed:
        raise RefreshError(
            f"added package(s) {unnamed} reach the Windows notice closure. That "
            "needs licence review, not a mechanical refresh; name each reviewed "
            "package with --admit-closure-addition NAME@VERSION."
        )
    stale = sorted((admitted | promoted) - gained)
    if stale:
        raise RefreshError(
            f"package(s) named for admission {stale} do not reach the Windows "
            "notice closure; refusing a review that does not describe this lock"
        )
    unnamed_removals = sorted(lost - admitted_removals - departed)
    if unnamed_removals:
        raise RefreshError(
            f"removed package(s) {unnamed_removals} were in the Windows notice "
            "closure. Review that nothing shipped still needs them and name each "
            "with --admit-closure-removal NAME@VERSION."
        )
    stale_removals = sorted(admitted_removals - lost)
    if stale_removals:
        raise RefreshError(
            f"package(s) named for removal {stale_removals} did not leave the "
            "Windows notice closure; refusing a review that does not describe this lock"
        )
    stale_departures = sorted(departed - lost)
    if stale_departures:
        raise RefreshError(
            f"package(s) named as leaving the closure {stale_departures} did not "
            "leave the Windows notice closure; refusing a review that does not describe this lock"
        )
    return frozenset(gained)


def uncovered_notice_closure(index: dict[str, Any], closure: set[str]) -> list[str]:
    """What the current Windows notice closure reaches and the index doesn't mark as noticed."""
    covered = {
        normalize_identity(row["identity"])
        for row in index["packages"]
        if row["windows_notice_population"] is True
    }
    return sorted({normalize_identity(identity) for identity in closure} - covered)


def check_notice_closure(repo: Path) -> int:
    """Refuse a cut whose dependency edges reach a package the notices don't cover.

    `population.source_sha256` binds which external packages the lock holds, not
    which of them Windows reaches, so an edge to a package already in the lock
    moves no digest. A cut with no refresh never reaches
    `require_explained_notice_closure`, so this asks the same question directly.
    A package leaving the closure stays noticed, which is the conservative side.
    A package that we changed is in neither, so it's looked for by itself.
    """
    meta, roots, index = query_cargo_metadata(repo), windows_roots(repo), load_index(repo)
    unlisted = unlisted_path_dependencies(meta, roots, declared_workspace_crates(repo), index)
    if unlisted:
        print(unlisted_message(unlisted), file=sys.stderr)
    closure = selected_external_identities(meta, roots)
    uncovered = uncovered_notice_closure(index, closure)
    if uncovered:
        print(
            f"the Windows notice closure reaches package(s) the notices don't cover: {uncovered}. "
            "Review each licence, then refresh with --admit-closure-promotion NAME@VERSION.",
            file=sys.stderr,
        )
    if unlisted or uncovered:
        return 1
    print(f"Windows notice closure covered: {len(closure)} external packages")
    return 0


def advance_git_index_rows(
    index: dict[str, Any], moved_git: list[tuple[dict[str, Any], dict[str, Any]]]
) -> None:
    """Point the committed index's git rows at the new revision.

    Purely mechanical: identity, source, the recorded vcs sha1, and every notice
    reference's revision and URL. The notice DIGESTS are deliberately untouched
    -- `git_source_substitutions` has already proved they still hold at the new
    revision, and rewriting one here would turn a proof into an assertion.
    """
    for old_row, new_row in moved_git:
        old_identity = f"{old_row['name']}@{old_row['version']} ({old_row['source']})"
        new_identity = f"{new_row['name']}@{new_row['version']} ({new_row['source']})"
        revision = git_source_revision(new_row["source"])
        old_revision = git_source_revision(old_row["source"])
        matched = 0
        for package in index["packages"]:
            if package["identity"] != old_identity:
                continue
            matched += 1
            package["identity"] = new_identity
            package["source"] = new_row["source"]
            if package.get("vcs", {}).get("git", {}).get("sha1") == old_revision:
                package["vcs"]["git"]["sha1"] = revision
            for reference in package["notice_references"]:
                source = reference["source"]
                if source.get("revision") == old_revision:
                    source["revision"] = revision
                if isinstance(source.get("source_url"), str):
                    source["source_url"] = source["source_url"].replace(
                        old_revision, revision
                    )
        if matched != 1:
            raise RefreshError(
                f"expected exactly one committed index row for {old_identity}, "
                f"found {matched}"
            )
    stale = [
        package["identity"]
        for package in index["packages"]
        if any(
            git_source_revision(old_row["source"]) in json.dumps(package)
            for old_row, _ in moved_git
        )
    ]
    if stale:
        raise RefreshError(
            f"index rows still reference a superseded git revision: {stale}"
        )


def admit_git_pin_vendor_delta(
    prior_vendor: set[str],
    fresh_vendor: set[str],
    moved_prefixes: tuple[str, ...],
) -> list[str]:
    """Return added members a git pin move may carry, or refuse.

    A first-party pin can grow files inside `vendor/<name>-<version>/`. Removals,
    and additions outside those prefixes, are not a pin move this script attests.
    """
    added = sorted(fresh_vendor - prior_vendor)
    removed = sorted(prior_vendor - fresh_vendor)
    added_outside = [name for name in added if not name.startswith(moved_prefixes)]
    if removed or added_outside:
        raise RefreshError(
            "the freshly vendored tree does not have the same member set as "
            f"the committed archive (added={added[:10]} removed={removed[:10]}). "
            "A pin move may add files only under the moved package prefix; "
            "removed files or additions outside that prefix are refused."
        )
    return [name for name in added if name.startswith(moved_prefixes)]


def checksum_attestation(data: bytes) -> tuple[Any, Any]:
    """The parts of a vendored `.cargo-checksum.json` that attest bytes."""
    try:
        manifest = json.loads(data)
    except ValueError as error:
        raise RefreshError(f"unreadable vendored checksum manifest: {error}") from None
    if not isinstance(manifest, dict) or not isinstance(manifest.get("files"), dict):
        raise RefreshError("vendored checksum manifest has no files map")
    return manifest["files"], manifest.get("package")


def build_git_substitutions(
    repo: Path,
    prior_archive_path: Path,
    moved_git: list[tuple[dict[str, Any], dict[str, Any]]],
    old_index: dict[str, Any],
    vendor_dir: Path | None,
    revendored: list[dict[str, Any]],
    removed_prefixes: tuple[str, ...] = (),
) -> dict[str, bytes]:
    """Produce the replacement bytes for a git pin move, and prove the scope.

    A fresh `cargo vendor` may change bytes of the moved packages and add files
    under those packages' prefixes. Every other vendored member must stay
    byte-for-byte unchanged. Removals, and additions outside the moved prefixes,
    still refuse, except the `vendor/<name>-<version>/` prefixes of registry
    packages the lock removes alongside the move: the caller drops those
    members and proves exactly they went. Registry `.gitignore` and
    `.gitattributes` files, which cargo vendor omits but a crate acquired
    from its .crate keeps, are carried from the prior archive when its
    checksum manifest vouches for them.
    """
    with tempfile.TemporaryDirectory(prefix="windows-rust-notice-vendor-") as scratch:
        if vendor_dir is None:
            vendor_root = Path(scratch) / "vendor"
            run_cargo_vendor(repo, vendor_root)
        else:
            vendor_root = vendor_dir
            if not vendor_root.is_dir():
                raise RefreshError(f"--vendor-dir is not a directory: {vendor_root}")

        prior_vendor: dict[str, str] = {}
        prior_manifests: dict[str, bytes] = {}
        moved_prefixes = tuple(
            f"vendor/{new_row['name']}-{new_row['version']}/"
            for _, new_row in moved_git
        )
        with tarfile.open(prior_archive_path, "r:gz") as tar:
            for member in tar:
                name = member.name
                if not member.isfile() or not name.startswith("vendor/") or name.startswith(removed_prefixes):
                    continue
                data = tar.extractfile(member).read()
                prior_vendor[name] = sha256_bytes(data)
                if name.endswith("/.cargo-checksum.json") and not name.startswith(moved_prefixes):
                    prior_manifests[name] = data
        fresh_vendor = {
            "vendor/" + str(path.relative_to(vendor_root)): path
            for path in vendor_root.rglob("*")
            if path.is_file()
        }
        carried: set[str] = set()
        carried_by_manifest: dict[str, dict[str, str]] = {}
        for name in prior_vendor.keys() - fresh_vendor.keys():
            if not name.endswith(("/.gitignore", "/.gitattributes")):
                continue
            crate, _, relative = name.removeprefix("vendor/").partition("/")
            manifest = f"vendor/{crate}/.cargo-checksum.json"
            if manifest not in prior_manifests or manifest not in fresh_vendor:
                continue
            files, package = checksum_attestation(prior_manifests[manifest])
            if package and files.get(relative) == prior_vendor[name]:
                carried.add(name)
                carried_by_manifest.setdefault(manifest, {})[relative] = files[relative]
        added_inside = admit_git_pin_vendor_delta(
            set(prior_vendor), set(fresh_vendor) | carried, moved_prefixes
        )

        substitutions: dict[str, bytes] = {}
        for name, digest in prior_vendor.items():
            if name in carried:
                continue
            data = fresh_vendor[name].read_bytes()
            if sha256_bytes(data) != digest:
                # A licence-identical upgrade writes its checksum manifest with
                # sorted keys and without cargo vendor's "$comment"; cargo
                # vendor writes it compactly. Outside the moved packages the
                # same file digests and package checksum are the same
                # attestation, so the prior bytes stay.
                if name in prior_manifests:
                    files, package = checksum_attestation(data)
                    for relative, ignore_digest in carried_by_manifest.get(name, {}).items():
                        files.setdefault(relative, ignore_digest)
                    if (files, package) == checksum_attestation(prior_manifests[name]):
                        continue
                substitutions[name] = data
        for name in added_inside:
            substitutions[name] = fresh_vendor[name].read_bytes()

        outside = sorted(
            name for name in substitutions if not name.startswith(moved_prefixes)
        )
        if outside:
            raise RefreshError(
                "re-vendoring changed files outside the packages whose pin moved "
                f"{sorted(moved_prefixes)}: {outside[:10]}. Refusing rather than "
                "carry a change nobody accounted for."
            )
        if not substitutions:
            raise RefreshError(
                "the lock moved a git pin but no vendored byte changed. Either the "
                "vendor tree is stale or the new revision is identical content; "
                "refusing rather than publish an archive that attests to the wrong "
                "revision."
            )

        verify_vendored_against_checkout(moved_git, old_index, vendor_root)
        substitutions |= git_source_substitutions(moved_git, old_index, revendored)
        for _, new_row in moved_git:
            revendored.append(
                {
                    "name": new_row["name"],
                    "version": new_row["version"],
                    "source": new_row["source"],
                    "substituted_members": sorted(
                        name
                        for name in substitutions
                        if name.startswith(
                            f"vendor/{new_row['name']}-{new_row['version']}/"
                        )
                    ),
                }
            )
        return substitutions


def verify_vendored_against_checkout(
    moved_git: list[tuple[dict[str, Any], dict[str, Any]]],
    old_index: dict[str, Any],
    vendor_root: Path,
) -> None:
    """Prove the vendored bytes really are the revision the lock now names.

    Everything else here compares the vendor tree against the *prior* archive,
    which cannot tell a correct tree from a stale one at the same name and
    version -- and `--vendor-dir` makes a stale tree an ordinary operator slip.
    A git dependency has no registry checksum to fall back on, so the check is
    against cargo's own checkout at the new revision.

    `Cargo.toml` and `.cargo-checksum.json` are excluded: cargo rewrites the
    first when vendoring and generates the second.
    """
    generated = {"Cargo.toml", ".cargo-checksum.json"}
    for _, new_row in moved_git:
        revision = git_source_revision(new_row["source"])
        checkout = cargo_git_checkout(new_row["source"], revision)
        path_in_vcs = index_path_in_vcs(old_index, new_row)
        crate_root = checkout / path_in_vcs if path_in_vcs else checkout
        vendored = vendor_root / f"{new_row['name']}-{new_row['version']}"
        compared = 0
        for path in sorted(vendored.rglob("*")):
            if not path.is_file():
                continue
            relative = path.relative_to(vendored)
            if str(relative) in generated:
                continue
            origin = crate_root / relative
            if not origin.is_file():
                raise RefreshError(
                    f"vendored file '{relative}' for {new_row['name']} is absent from "
                    f"the {revision} checkout; the vendor tree does not match the lock"
                )
            if sha256_file(origin) != sha256_file(path):
                raise RefreshError(
                    f"vendored file '{relative}' for {new_row['name']} does not match "
                    f"the {revision} checkout. The vendor tree is for a different "
                    "revision -- re-run without --vendor-dir."
                )
            compared += 1
        if compared == 0:
            raise RefreshError(
                f"nothing was comparable for {new_row['name']} at {revision}; a check "
                "that verifies zero files is not a check"
            )


def index_path_in_vcs(old_index: dict[str, Any], new_row: dict[str, Any]) -> str:
    """Where in its repository a git dependency's crate lives."""
    identity = f"{new_row['name']}@{new_row['version']}"
    rows = [
        package
        for package in old_index["packages"]
        if f"{package['name']}@{package['version']}" == identity
    ]
    if len(rows) != 1:
        raise RefreshError(
            f"expected exactly one committed index row for {identity}, found {len(rows)}"
        )
    return rows[0].get("vcs", {}).get("path_in_vcs", "")


def git_source_substitutions(
    moved_git: list[tuple[dict[str, Any], dict[str, Any]]],
    old_index: dict[str, Any],
    revendored: list[dict[str, Any]],
) -> dict[str, bytes]:
    """Rebuild `spl-source.tar` at the new revision, and prove the licence held.

    The archive carries the first-party git dependency's full repository source
    because the vendored crate directory does not contain the repository's
    LICENSE -- the notices reference it as a git blob. That makes the licence a
    thing to re-verify, not assume: if it moved, the notices file is stale and
    regenerating it is out of this script's scope.
    """
    revisions = {git_source_revision(new_row["source"]) for _, new_row in moved_git}
    if len(revisions) != 1:
        raise RefreshError(
            f"git pins moved to more than one revision {sorted(revisions)}; this "
            "script assumes one first-party repository per refresh"
        )
    revision = revisions.pop()
    checkout = cargo_git_checkout(moved_git[0][1]["source"], revision)

    for _, new_row in moved_git:
        identity = f"{new_row['name']}@{new_row['version']}"
        rows = [
            package
            for package in old_index["packages"]
            if f"{package['name']}@{package['version']}" == identity
        ]
        if len(rows) != 1:
            raise RefreshError(
                f"expected exactly one committed index row for {identity}, found {len(rows)}"
            )
        for reference in rows[0]["notice_references"]:
            source = reference["source"]
            if source.get("kind") != "git-blob":
                continue
            member = checkout / source["member"]
            if not member.is_file():
                raise RefreshError(
                    f"{identity}'s notice source '{source['member']}' is absent at "
                    f"{revision}; the notices file is stale and regenerating it is "
                    "out of this script's scope"
                )
            data = member.read_bytes()
            if (
                sha256_bytes(data) != reference["sha256"]
                or len(data) != reference["bytes"]
            ):
                raise RefreshError(
                    f"{identity}'s licence text changed at {revision}. The notices "
                    "file is an input here, not an output -- regenerate it and the "
                    "index's notice spans before refreshing the archive."
                )

    return {"spl-source.tar": source_tar(checkout)}


def source_tar(checkout: Path) -> bytes:
    """Archive a first-party checkout as a source offer.

    Cargo's git checkout is itself a git repository. Its `.git` directory holds
    the fetching machine's absolute paths and reflog identity, which are not
    source and must never be published.
    """
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w", format=tarfile.PAX_FORMAT) as tar:
        for path in sorted(checkout.rglob("*")):
            relative = path.relative_to(checkout)
            if path.name == ".cargo-ok" or ".git" in relative.parts:
                continue
            info = tar.gettarinfo(str(path), arcname=str(relative))
            # The archive is a source offer, not a filesystem image. Ownership
            # from whichever machine produced it is noise at best and a leak at
            # worst (VPE principle 8), and a checkout mtime is whenever cargo
            # happened to fetch -- normalizing both is what lets a second
            # operator rebuild this member and get the same bytes.
            info.uid = 0
            info.gid = 0
            info.uname = "root"
            info.gname = "root"
            info.mtime = 0
            if info.isfile():
                with path.open("rb") as handle:
                    tar.addfile(info, handle)
            else:
                tar.addfile(info)
    return buffer.getvalue()


def cargo_git_checkout(source: str, revision: str) -> Path:
    """Locate cargo's own checkout of a git dependency at `revision`.

    Deliberately reads what cargo resolved rather than cloning independently: a
    second clone is a second answer to "what is at this revision", and the point
    is to attest to the bytes that were actually built.
    """
    root = Path.home() / ".cargo" / "git" / "checkouts"
    candidates = sorted(root.glob(f"*/{revision[:7]}"))
    if len(candidates) != 1:
        raise RefreshError(
            f"expected exactly one cargo git checkout for {source} at {revision}, "
            f"found {len(candidates)}. Run `cargo fetch --locked --manifest-path "
            "core/Cargo.toml` in this checkout first."
        )
    return candidates[0]


# Licence identifiers an added, promoted or upgraded registry package may carry.
# Anything else, including a copyleft or unknown identifier anywhere in the
# expression, refuses, except the elected flat disjunction of a named addition
# or promotion (`--admit-closure-addition`, `--admit-licence-election` or
# `--admit-closure-promotion`; `elected_permissive_alternative`).
PERMISSIVE_LICENSE_IDS = frozenset(
    {
        "0BSD",
        "Apache-2.0",
        "BSD-1-Clause",
        "BSD-2-Clause",
        "BSD-3-Clause",
        "BSL-1.0",
        "CC0-1.0",
        "ISC",
        "MIT",
        "MIT-0",
        "Unicode-3.0",
        "Unicode-DFS-2016",
        "Unlicense",
        "Zlib",
        # libbz2-rs-sys keeps bzip2's own BSD-style licence, as core/deny.toml says.
        "bzip2-1.0.6",
    }
)
LICENSE_FILE_PREFIXES = ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE")
REUSE_LICENSE_DIRECTORY = "LICENSES"


def crate_licence_files(directory: Path) -> list[Path]:
    """A crate's own licence texts: its top-level licence files, then the
    regular files directly inside a top-level REUSE `LICENSES/` directory
    (https://reuse.software/spec/). Some crates publish their texts only
    there (mail-parser and hashify carry `LICENSES/Apache-2.0.txt` and
    `LICENSES/MIT.txt`); nothing deeper and no symlink is read."""
    found = [
        path for path in sorted(directory.iterdir())
        if path.is_file() and not path.is_symlink()
        and path.name.upper().startswith(LICENSE_FILE_PREFIXES)
    ]
    reuse = directory / REUSE_LICENSE_DIRECTORY
    if reuse.is_dir() and not reuse.is_symlink():
        found += [
            path for path in sorted(reuse.iterdir())
            if path.is_file() and not path.is_symlink()
        ]
    return found


def licence_members(files: Iterable[str]) -> list[str]:
    """The same of a tree that was read already: `crate_licence_files` by name."""
    top = [name for name in files if "/" not in name and name.upper().startswith(LICENSE_FILE_PREFIXES)]
    reuse = f"{REUSE_LICENSE_DIRECTORY}/"
    return sorted(top) + sorted(
        name for name in files if name.startswith(reuse) and "/" not in name[len(reuse):]
    )


def vendored_package_metadata(
    vendor_root: Path, added: list[dict[str, Any]]
) -> dict[str, Any]:
    """The added packages' own `[package]` tables, read from the vendored
    manifests. Windows-filtered cargo metadata omits packages no Windows
    target reaches, which is exactly what an admitted addition is."""
    packages = []
    for row in added:
        manifest = vendor_root / f"{row['name']}-{row['version']}" / "Cargo.toml"
        if not manifest.is_file():
            raise RefreshError(f"cargo vendor produced no manifest for {row['name']} {row['version']}")
        table = tomllib.loads(manifest.read_text())["package"]
        packages.append({**table, "source": row["source"]})
    return {"packages": packages}


def licence_ids(expression: str | None) -> set[str]:
    """Every licence identifier an SPDX expression names, operators dropped."""
    return {
        token
        for token in (expression or "").replace("(", " ").replace(")", " ").replace("/", " OR ").split()
        if token not in {"OR", "AND", "WITH"}
    }


def elected_permissive_alternative(expression: str | None) -> str | None:
    """The first alternative of a flat SPDX disjunction made only of
    permissive identifiers (one, or several joined by AND), or None.

    Only the plain `A OR B` shape is read, and every alternative must be
    well formed (`id` or `id AND id ...`): parentheses, WITH in any case, an
    operator in the wrong case or place, an empty alternative or a single
    alternative return None, so they stay under the wholly-permissive rule.
    The one WITH read is an alternative that is exactly `id WITH
    LLVM-exception`, the exception the upgrade path already admits: it is well
    formed but never elected, so another alternative must still be wholly
    permissive."""
    if not expression or "(" in expression or ")" in expression:
        return None
    operators = {"OR", "AND", "WITH"}
    tokens = expression.replace("/", " OR ").split()
    alternatives: list[list[str]] = [[]]
    for token in tokens:
        if token == "OR":
            alternatives.append([])
        else:
            alternatives[-1].append(token)
    if len(alternatives) < 2:
        return None
    for alternative in alternatives:
        if (len(alternative) == 3 and alternative[1] == "WITH"
                and alternative[2] == "LLVM-exception"
                and alternative[0].upper() not in operators):
            continue
        if len(alternative) % 2 == 0 or not all(
            token.upper() not in operators if index % 2 == 0 else token == "AND"
            for index, token in enumerate(alternative)
        ):
            return None
    for alternative in alternatives:
        if "WITH" in alternative:
            continue
        if all(token in PERMISSIVE_LICENSE_IDS for token in alternative[::2]):
            return " ".join(alternative)
    return None


def require_permissive_additions(
    meta: dict[str, Any],
    added: list[dict[str, Any]],
    elect_permissive: frozenset[tuple[str, str]] = frozenset(),
) -> dict[tuple[str, str], dict[str, Any]]:
    """Return the manifest table for each added package after checking its licence.

    Every identifier in the expression must be permissive, with one scoped
    exception: a package named in `elect_permissive` (a reviewed
    `--admit-closure-addition`, `--admit-licence-election` or
    `--admit-closure-promotion`) may declare a
    flat disjunction with one wholly permissive alternative, which that named
    review elects (an `id WITH LLVM-exception` alternative is well formed there
    but never elected). Unnamed packages, parentheses and any other WITH keep
    the wholly-permissive rule."""
    by_id = {(p["name"], p["version"]): p for p in meta["packages"] if p.get("source")}
    found = {}
    for row in added:
        package = by_id.get((row["name"], row["version"]))
        if package is None:
            raise RefreshError(
                f"no manifest describes added package {row['name']} {row['version']}"
            )
        expression = package.get("license") or ""
        ids = licence_ids(expression)
        if ((row["name"], row["version"]) in elect_permissive
                and elected_permissive_alternative(expression) is not None):
            found[(row["name"], row["version"])] = package
            continue
        if not ids or not ids <= PERMISSIVE_LICENSE_IDS:
            raise RefreshError(
                f"added package {row['name']} {row['version']} declares licence "
                f"{expression!r}, outside the permissive set this script admits "
                "without review"
            )
        found[(row["name"], row["version"])] = package
    return found


def http_fetch(url: str) -> tuple[int, bytes]:
    """`(status, body)` for one HTTPS GET; the only network read this script
    makes itself, outside `cargo vendor`."""
    request = urllib.request.Request(
        url, headers={"User-Agent": "solstone-windows-rust-notices-refresh"}
    )
    try:
        with urllib.request.urlopen(request, timeout=60) as response:
            return response.status, response.read()
    except urllib.error.HTTPError as error:
        return error.code, b""
    except urllib.error.URLError as error:
        raise RefreshError(
            f"could not fetch {url}: {error.reason}. This step needs network "
            "egress to the package's upstream repository; if this session has no "
            "venue for that, stop here and say so rather than improvising one."
        ) from error


def git_blob_sha1(data: bytes) -> str:
    """The id git gives a blob with these bytes."""
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def github_repository(repository: str | None) -> tuple[str, str]:
    """`(owner, name)` of a GitHub repository URL, or a refusal."""
    match = re.fullmatch(
        r"https://github\.com/([A-Za-z0-9_.-]+)/([A-Za-z0-9_.-]+?)(?:\.git)?/?",
        repository or "",
    )
    if match is None:
        raise RefreshError(
            f"repository {repository!r} is not a GitHub repository URL; this "
            "script can only pin an upstream licence text to a GitHub revision"
        )
    return match.group(1), match.group(2)


def pinned_upstream_licence_references(
    name: str,
    repository: str | None,
    vcs: dict[str, Any],
    fetch: Any,
) -> list[tuple[dict[str, Any], bytes]]:
    """Licence texts for a crate whose archive publishes none, read from its
    upstream repository at the revision `.cargo_vcs_info.json` records.

    The crate's own directory in that repository is searched first, then each
    parent up to the repository root; the first directory holding licence
    files supplies them all. A directory without any supplies the files directly
    inside its REUSE `LICENSES/` (cookie-factory keeps its MIT text only at
    `LICENSES/MIT.txt`). Each text must hash to the blob id the revision's
    tree lists for it, so the bytes are the ones the revision holds and not
    merely whatever the URL served. A file name is matched with surrounding
    whitespace ignored (mriise/smol-base-x keeps its MIT text as ` LICENSE`),
    and the raw URL quotes the path.
    """
    owner, repo_name = github_repository(repository)
    revision = (vcs.get("git") or {}).get("sha1", "")
    if not re.fullmatch(r"[0-9a-f]{40}", revision):
        raise RefreshError(
            f"{name} records no upstream revision in .cargo_vcs_info.json, so its "
            "licence text cannot be pinned"
        )
    tree_url = (
        f"https://api.github.com/repos/{owner}/{repo_name}/git/trees/{revision}?recursive=1"
    )
    status, body = fetch(tree_url)
    if status != 200:
        raise RefreshError(f"{tree_url} answered HTTP {status}")
    tree = json.loads(body)
    if tree.get("truncated"):
        raise RefreshError(f"{tree_url} returned a truncated tree")
    blobs = {item["path"]: item["sha"] for item in tree["tree"] if item["type"] == "blob"}
    directory = vcs.get("path_in_vcs", "").strip("/")
    while True:
        prefix = f"{directory}/" if directory else ""
        members = sorted(
            path
            for path in blobs
            if path.startswith(prefix)
            and "/" not in path[len(prefix):]
            and path[len(prefix):].strip().upper().startswith(LICENSE_FILE_PREFIXES)
        )
        reuse = f"{prefix}{REUSE_LICENSE_DIRECTORY}/"
        members = members or sorted(
            path
            for path in blobs
            if path.startswith(reuse) and "/" not in path[len(reuse):]
        )
        if members or not directory:
            break
        directory = directory.rpartition("/")[0]
    if not members:
        raise NoUpstreamLicenceText(
            f"{name} publishes no licence text in its crate archive or in "
            f"{owner}/{repo_name} at {revision}; it needs a reviewed text of its own",
            revision, sorted(blobs),
        )
    references = []
    for member in members:
        url = f"https://raw.githubusercontent.com/{owner}/{repo_name}/{revision}/{urllib.parse.quote(member)}"
        status, data = fetch(url)
        if status != 200:
            raise RefreshError(f"{url} answered HTTP {status}")
        if git_blob_sha1(data) != blobs[member]:
            raise RefreshError(
                f"{url} does not hash to the blob {blobs[member]} its revision lists"
            )
        references.append(
            (
                {
                    "bytes": len(data),
                    "sha256": sha256_bytes(data),
                    "source": {
                        "git_blob_match": True,
                        "git_blob_sha1": blobs[member],
                        "http_status": status,
                        "kind": "pinned-upstream-git-blob",
                        "member": member,
                        "repository": f"https://github.com/{owner}/{repo_name}",
                        "revision": revision,
                        "source_url": url,
                    },
                },
                data,
            )
        )
    return references


# Canonical licence texts that may stand in for a crate publishing none
# (`--admit-canonical-licence-text`). Each template is the licence's standard
# text with its copyright line as the placeholder below; only that line is
# ever replaced, and the template's digest is checked on every use.
CANONICAL_COPYRIGHT_PLACEHOLDER = "Copyright (c) <year> <copyright holders>"
CANONICAL_LICENCE_TEMPLATES = {
    "MIT": {
        "reference_url": "https://spdx.org/licenses/MIT.html",
        "sha256": "24f09d6d1dc1534b8efcaca939ddec1969cac255471aae25d299ab8e81ada29f",
        "text": b"""MIT License

Copyright (c) <year> <copyright holders>

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
""",
    },
}
COPYRIGHT_NONE_STATED = "none stated"
# Archive members that are not the authors' own source: prebuilt objects,
# binaries or bundles by name or by leading bytes, and directories that
# conventionally hold vendored third-party code.
PREBUILT_SUFFIXES = (
    ".a", ".lib", ".o", ".obj", ".so", ".dylib", ".dll", ".exe", ".wasm",
    ".rlib", ".pdb", ".node", ".jar", ".class", ".pyd", ".zip", ".tar", ".gz",
    ".bin", ".tgz", ".xz", ".bz2", ".zst", ".7z", ".rar", ".msi", ".deb", ".rpm",
)
PREBUILT_SIGNATURES = (
    b"\x7fELF",  # ELF
    b"MZ",  # PE
    b"\xfe\xed\xfa\xce", b"\xce\xfa\xed\xfe",  # Mach-O 32-bit
    b"\xfe\xed\xfa\xcf", b"\xcf\xfa\xed\xfe",  # Mach-O 64-bit
    b"\xca\xfe\xba\xbe", b"\xbe\xba\xfe\xca",  # Mach-O universal
    b"\x00asm",  # WebAssembly
    b"!<arch>",  # static library
    b"PK\x03\x04",  # zip
    b"\x1f\x8b",  # gzip
    b"\xfd7zXZ",  # xz
    b"7z\xbc\xaf",  # 7-Zip
    b"\xd0\xcf\x11\xe0",  # compound document (msi)
)
PREBUILT_SIGNATURE_BYTES = max(len(signature) for signature in PREBUILT_SIGNATURES)
VENDORED_DIRECTORIES = frozenset({
    "vendor", "vendored", "third_party", "third-party", "thirdparty",
    "3rdparty", "external", "extern", "deps",
})
PERMISSIVE_LICENSE_NAMES = frozenset(identifier.lower() for identifier in PERMISSIVE_LICENSE_IDS)
LICENCE_NAME_WORDS = ("LICEN", "COPYING", "COPYRIGHT", "NOTICE", "EULA")
NON_PERMISSIVE_LICENCE_NAME = re.compile(
    r"(?:[al]?gpl|mpl|epl|cddl|eupl|osl|cc-by(?:-[a-z]+)*)(?:-?\d[\d.]*)?(?:-only|-or-later|\+)?",
    re.IGNORECASE,
)


def canonical_guard_licence_member(path: str) -> bool:
    """Whether a file may be a licence text, read broadly for the canonical
    text admission only: any path component containing LICEN, COPYING,
    COPYRIGHT, NOTICE or EULA (so `licenses/` in any case), or a file name,
    whole or less its last suffix, that names a licence: a permissive
    identifier (`MIT`, `mit.txt`, `Apache-2.0.md`) or a copyleft family
    (`GPL-3.0.txt`, `gpl.txt`, `LGPL-2.1`, `MPL-2.0.txt`). Rust sources are
    exempt from the file name rules only, so `src/zlib.rs` stays source."""
    parts = Path(path).parts
    lowered = parts[-1].lower()
    suffix = Path(lowered).suffix
    names = () if suffix == ".rs" else (lowered, lowered.removesuffix(suffix))
    return any(word in part.upper() for part in parts for word in LICENCE_NAME_WORDS) or any(
        name in PERMISSIVE_LICENSE_NAMES or NON_PERMISSIVE_LICENCE_NAME.fullmatch(name)
        for name in names
    )


def check_single_printable_line(value: str, what: str) -> None:
    if not value or value != value.strip() or not value.isprintable():
        raise RefreshError(f"{what} {value!r} must be one printable line with no surrounding whitespace")


def check_copyright_line(line: str) -> None:
    check_single_printable_line(line, "copyright line")
    if not line.startswith("Copyright "):
        raise RefreshError(f"copyright line {line!r} must begin 'Copyright '")


def compose_canonical_licence_text(identifier: str, copyright_line: str) -> tuple[dict[str, Any], bytes]:
    """`(template, text)`: the held canonical text of `identifier` with only
    its copyright line replaced."""
    template = CANONICAL_LICENCE_TEMPLATES.get(identifier)
    if template is None:
        raise RefreshError(
            f"this script holds no canonical text for {identifier!r} yet; "
            f"it holds {sorted(CANONICAL_LICENCE_TEMPLATES)}"
        )
    if sha256_bytes(template["text"]) != template["sha256"]:
        raise RefreshError(f"held canonical {identifier} template does not match its digest")
    check_copyright_line(copyright_line)
    placeholder = CANONICAL_COPYRIGHT_PLACEHOLDER.encode()
    if template["text"].count(placeholder) != 1:
        raise RefreshError(f"held canonical {identifier} template has no single copyright line")
    return template, template["text"].replace(placeholder, copyright_line.encode())


def canonical_licence_reference(
    package: dict[str, Any],
    members: dict[str, bytes],
    vcs: dict[str, Any],
    copyright: tuple[str, str] | None,
    fetch: Any,
) -> tuple[dict[str, Any], bytes]:
    """The canonical text of a crate's one declared licence, for a reviewed
    crate that publishes no licence text anywhere.

    `members` maps each regular file in the crate archive, by path relative to
    its root, to at least its first `PREBUILT_SIGNATURE_BYTES` bytes. The
    crate must declare exactly one permissive identifier this script holds a
    canonical text for; neither its archive nor the upstream revision's tree
    may hold a file `canonical_guard_licence_member` reads as a licence text,
    and the upstream lookup `pinned_upstream_licence_references` makes must
    find none. The archive check for prebuilt objects, binaries and vendored
    directories is a guard, not the whole review: the named admission is the
    operator's statement that the crate is its authors' own source.

    `copyright` is the operator's `(source, line)` for a copyright line the
    authors state themselves, or None when the operator has said they state
    none; the line is then built from the manifest `repository`, never from
    `authors`, the repository owner or the commit log.
    """
    name, version = package["name"], package["version"]
    declaration = package.get("license") or ""
    if (not re.fullmatch(r"[A-Za-z0-9.+-]+", declaration)
            or declaration.upper() in {"OR", "AND", "WITH"}):
        raise RefreshError(
            f"{name} {version} declares {declaration!r}; a canonical text stands in "
            "only for a single licence identifier"
        )
    if declaration not in PERMISSIVE_LICENSE_IDS:
        raise RefreshError(f"{name} {version} declares {declaration!r}, which is not permissive")
    if package.get("license-file"):
        raise RefreshError(f"{name} {version} declares a licence file; a canonical text is not needed")
    for member, leading in sorted(members.items()):
        parts = Path(member).parts
        lowered = Path(member).name.lower()
        if canonical_guard_licence_member(member):
            raise RefreshError(
                f"{name} {version} publishes licence material {member!r} in its crate "
                "archive; a canonical text is not needed"
            )
        if (lowered.endswith(PREBUILT_SUFFIXES) or ".so." in lowered
                or leading.startswith(PREBUILT_SIGNATURES)):
            raise RefreshError(
                f"{name} {version} ships prebuilt object or binary {member!r}; a "
                "canonical text covers only the authors' own source"
            )
        if VENDORED_DIRECTORIES & {part.lower() for part in parts[:-1]}:
            raise RefreshError(
                f"{name} {version} ships a vendored directory ({member!r}); a "
                "canonical text covers only the authors' own source"
            )
    repository = package.get("repository")
    try:
        found = pinned_upstream_licence_references(name, repository, vcs, fetch)
    except NoUpstreamLicenceText as error:
        elsewhere = [path for path in error.paths if canonical_guard_licence_member(path)]
        if elsewhere:
            raise RefreshError(
                f"{name} {version} upstream holds licence material {elsewhere} at "
                f"{error.revision}; review which applies rather than a canonical text"
            ) from error
        revision = error.revision
    else:
        raise RefreshError(
            f"{name} {version} upstream publishes {[ref['source']['member'] for ref, _ in found]}; "
            "a canonical text is not needed"
        )
    if copyright is None:
        copyright_source = COPYRIGHT_NONE_STATED
        copyright_line = f"Copyright (c) the {name} authors ({repository.removesuffix('/')})"
    else:
        copyright_source, copyright_line = copyright
    template, data = compose_canonical_licence_text(declaration, copyright_line)
    return {
        "bytes": len(data),
        "sha256": sha256_bytes(data),
        "source": {
            "copyright_line": copyright_line,
            "copyright_source": copyright_source,
            "declaration": declaration,
            "kind": "canonical-license-text",
            "license_identifier": declaration,
            "repository": repository,
            "template_reference_url": template["reference_url"],
            "template_sha256": template["sha256"],
            "upstream_revision_without_text": revision,
        },
    }, data


def parse_canonical_admissions(
    admissions: list[str], copyrights: list[list[str]], none_stated: list[str],
) -> dict[tuple[str, str], tuple[str, str] | None]:
    """`--admit-canonical-licence-text NAME@VERSION` operands, each mapped to
    the `(source, line)` of its `--canonical-copyright NAME@VERSION SOURCE
    LINE`, or to None when `--canonical-copyright-none NAME@VERSION` says the
    authors state no copyright line. Each admission needs exactly one of the
    two; neither is implied."""
    result: dict[tuple[str, str], tuple[str, str] | None] = {}
    for value in admissions:
        (key,) = parse_admissions([value])
        if key in result:
            raise RefreshError(f"--admit-canonical-licence-text names {value!r} twice")
        result[key] = None
    decided: set[tuple[str, str]] = set()

    def decide(flag: str, identity: str) -> tuple[str, str]:
        (key,) = parse_admissions([identity])
        if key not in result:
            raise RefreshError(
                f"{flag} names {identity!r}, which no --admit-canonical-licence-text admits"
            )
        if key in decided:
            raise RefreshError(
                f"{identity!r} is named more than once across --canonical-copyright "
                "and --canonical-copyright-none"
            )
        decided.add(key)
        return key

    for identity, source, line in copyrights:
        key = decide("--canonical-copyright", identity)
        check_single_printable_line(source, "--canonical-copyright source")
        if source == COPYRIGHT_NONE_STATED:
            raise RefreshError("--canonical-copyright source must say where the authors state the line")
        check_copyright_line(line)
        result[key] = (source, line)
    for identity in none_stated:
        decide("--canonical-copyright-none", identity)
    undecided = sorted(f"{name}@{version}" for name, version in set(result) - decided)
    if undecided:
        raise RefreshError(
            f"canonical licence text admission(s) {undecided} need either "
            "--canonical-copyright NAME@VERSION SOURCE LINE or --canonical-copyright-none NAME@VERSION"
        )
    return result


def standard_apache_reference(
    package: dict[str, Any], has_text: bool, fetch: Any
) -> tuple[dict[str, Any], bytes]:
    """The standard Apache-2.0 text, for a reviewed crate that offers that
    licence and publishes no text."""
    if has_text or package.get("license") not in (
        "Apache-2.0", "Apache-2.0 OR MIT", "MIT OR Apache-2.0", "MIT/Apache-2.0"
    ):
        raise RefreshError("standard Apache text requires an absent text and an explicit Apache-2.0 licence option")
    url = "https://www.apache.org/licenses/LICENSE-2.0.txt"
    status, data = fetch(url)
    if status != 200 or sha256_bytes(data) != "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30":
        raise RefreshError("canonical Apache-2.0 licence text could not be acquired")
    return {"bytes": len(data), "sha256": sha256_bytes(data), "source": {
        "kind": "standard-license-text", "source_url": url,
        "license_identifier": "Apache-2.0", "declaration": package["license"],
    }}, data


def added_package_rows(
    added: list[dict[str, Any]],
    metadata: dict[tuple[str, str], dict[str, Any]],
    vendor_root: Path,
    in_closure: frozenset[tuple[str, str]] = frozenset(),
    fetch: Any = http_fetch,
    standard_apache: frozenset[tuple[str, str]] = frozenset(),
) -> tuple[list[dict[str, Any]], dict[str, bytes], dict[str, bytes]]:
    """Index rows, vendored archive members and new notice texts for admitted
    additions.

    A row outside the Windows notice closure matches how the index records
    such a package: its licence texts are referenced by crate archive member,
    and none of them enters the NOTICES file. A row inside it -- one named for
    admission -- is a notice population row, which must have texts: the crate
    archive's own, or failing those its pinned upstream repository's. Those
    texts are returned by digest for the NOTICES file.
    """
    rows, members, texts = [], {}, {}
    for lock_row in added:
        name, version = lock_row["name"], lock_row["version"]
        directory = vendor_root / f"{name}-{version}"
        if not directory.is_dir():
            raise RefreshError(f"cargo vendor produced no directory for {name} {version}")
        for path in sorted(directory.rglob("*")):
            if path.is_symlink() or not (path.is_file() or path.is_dir()):
                raise RefreshError(f"non-regular vendored member: {path}")
            if path.is_file():
                members[f"vendor/{name}-{version}/{path.relative_to(directory).as_posix()}"] = (
                    path.read_bytes()
                )
        references = []
        for path in crate_licence_files(directory):
            data = path.read_bytes()
            references.append(
                (
                    {
                        "bytes": len(data),
                        "sha256": sha256_bytes(data),
                        "source": {
                            "archive_sha256": lock_row["checksum"],
                            "kind": "cargo-registry-archive",
                            "member": path.relative_to(directory).as_posix(),
                            "source_url": f"https://static.crates.io/crates/{name}/{name}-{version}.crate",
                        },
                    },
                    data,
                )
            )
        vcs_path = directory / ".cargo_vcs_info.json"
        vcs = {}
        if vcs_path.is_file():
            recorded = json.loads(vcs_path.read_text())
            vcs = {key: recorded[key] for key in ("git", "path_in_vcs") if key in recorded}
        package = metadata[(name, version)]
        population = (name, version) in in_closure
        if population:
            if (name, version) in standard_apache:
                has_text = bool(references)
                if not has_text:
                    try:
                        pinned_upstream_licence_references(
                            name, package.get("repository"), vcs, fetch
                        )
                        has_text = True
                    except NoUpstreamLicenceText as error:
                        has_text = any(map(canonical_guard_licence_member, error.paths))
                references = [standard_apache_reference(package, has_text, fetch)]
            elif not references:
                references = pinned_upstream_licence_references(
                    name, package.get("repository"), vcs, fetch
                )
            for reference, data in references:
                texts[reference["sha256"]] = data
        rows.append(
            {
                "archive_sha256": lock_row["checksum"],
                "identity": f"{name}@{version} ({lock_row['source']})",
                "license_expression": package.get("license"),
                "name": name,
                "notice_references": [reference for reference, _ in references],
                "notice_status": "texts-acquired" if references else "upstream-named-text-absent",
                "repository": package.get("repository"),
                "source": lock_row["source"],
                "vcs": vcs,
                "version": version,
                "windows_notice_population": population,
            }
        )
    return rows, members, texts


def acquire_registry_upgrade(row: dict[str, Any], vendor: Path, fetch: Any = http_fetch) -> None:
    """Acquire one lock-verified .crate, without resolving or vendoring the workspace."""
    name, version = row["name"], row["version"]
    if not re.fullmatch(r"[A-Za-z0-9_-]+", name):
        raise RefreshError(f"unsafe registry package name: {name!r}")
    url = f"https://static.crates.io/crates/{name}/{name}-{version}.crate"
    status, data = fetch(url)
    if status != 200 or sha256_bytes(data) != row["checksum"]:
        raise RefreshError(f"registry archive failed HTTP/checksum verification: {name} {version}")
    prefix = f"{name}-{version}/"
    files = {}
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        seen = set()
        for member in archive:
            relative = member.name.removeprefix(prefix)
            path = Path(relative)
            if (not member.name.startswith(prefix) or not relative
                    or path.drive or path.is_absolute() or ".." in path.parts
                    or relative != path.as_posix() or relative in seen
                    or not (member.isfile() or member.isdir())):
                raise RefreshError(f"unsafe or duplicate registry archive member: {member.name}")
            seen.add(relative)
            if member.isfile():
                files[relative] = archive.extractfile(member).read()
    if ".cargo-checksum.json" in files or "Cargo.toml" not in files:
        raise RefreshError(f"registry archive has invalid Cargo manifests: {name} {version}")
    directory = vendor / f"{name}-{version}"
    directory.mkdir(parents=True)
    for relative, content in files.items():
        destination = directory / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(content)
    checks = {"package": row["checksum"],
              "files": {path: sha256_bytes(content) for path, content in files.items()}}
    (directory / ".cargo-checksum.json").write_text(json.dumps(checks, sort_keys=True))


def source_header_references(
    old_row: dict[str, Any], old_files: dict[str, bytes], new_files: dict[str, bytes],
    new_lock_row: dict[str, Any],
    check_copyrights: bool = False,
) -> list[dict[str, Any]]:
    """Carry each indexed source-file header across an upgrade whose bytes did not move.

    Some crates keep their terms in file headers, so the index holds a byte range
    of the source file rather than a whole licence file. Those ranges move to the
    new archive only when their bytes are identical and no file gained, lost or
    changed a copyright statement, so nothing new needs a notice.
    """
    headers = [ref for ref in old_row["notice_references"] if "byte_end_exclusive" in ref]
    if not headers and not check_copyrights:
        return []
    identity = old_row["identity"]

    def copyright_lines(files: dict[str, bytes]) -> dict[str, list[bytes]]:
        found = {name: [line for line in data.splitlines() if b"copyright" in line.lower()]
                 for name, data in files.items() if name != ".cargo-checksum.json"}
        return {name: lines for name, lines in found.items() if lines}

    if copyright_lines(old_files) != copyright_lines(new_files):
        raise RefreshError(f"upgraded package copyright statements changed: {identity}")
    carried = []
    for reference in headers:
        member = reference["source"]["member"]
        span = slice(reference["byte_start_inclusive"], reference["byte_end_exclusive"])
        old, new = old_files.get(member), new_files.get(member)
        if (old is None or new is None
                or sha256_bytes(old) != reference["source_sha256"]
                or sha256_bytes(old[span]) != reference["sha256"]
                or new[span] != old[span]):
            raise RefreshError(f"upgraded package source header changed: {identity}: {member}")
        carried.append({
            **reference,
            "source": {
                **reference["source"],
                "archive_sha256": new_lock_row["checksum"],
                "source_url": (
                    "https://static.crates.io/crates/"
                    f"{new_lock_row['name']}/{new_lock_row['name']}-{new_lock_row['version']}.crate"
                ),
            },
            "source_sha256": sha256_bytes(new),
        })
    return carried


def reviewed_notice_source_removal(
    row: dict[str, Any], old_files: dict[str, bytes], new_files: dict[str, bytes],
    removed: frozenset[str],
) -> dict[str, Any]:
    """Drop only reviewed, acquired sources whose indexed texts are absent."""
    references = row["notice_references"]
    for member in sorted(removed):
        selected = [ref for ref in references if ref["source"].get("member") == member]
        if not selected or member not in old_files or member in new_files:
            raise RefreshError(f"removed notice source must be indexed and absent: {member}")
        raw = old_files[member]
        for ref in selected:
            data = raw[ref.get("byte_start_inclusive", 0):ref.get("byte_end_exclusive", len(raw))]
            if (not data or len(data) != ref["bytes"] or sha256_bytes(data) != ref["sha256"]
                    or ("source_sha256" in ref and sha256_bytes(raw) != ref["source_sha256"])):
                raise RefreshError(f"removed notice source fails prior indexed span: {member}")
            if any(data in content for content in new_files.values()):
                raise RefreshError(f"removed notice text survives in the new crate: {member}")
    return {**row, "notice_references": [
        ref for ref in references if ref["source"].get("member") not in removed
    ]}


def upgraded_package_rows(
    prior: Path, index: dict[str, Any],
    upgrades: list[tuple[dict[str, Any], dict[str, Any]]],
    fetch: Any = http_fetch,
    notice_source_removals: frozenset[tuple[str, str, str]] = frozenset(),
) -> tuple[list[dict[str, Any]], dict[str, bytes]]:
    """Keep licence texts identical except explicitly reviewed absent sources."""
    rows, members = [], {}
    with tempfile.TemporaryDirectory(prefix="windows-rust-upgrade-") as scratch, tarfile.open(prior) as archive:
        vendor = Path(scratch)
        for left, right in upgrades:
            identity = f"{left['name']}@{left['version']} ({left['source']})"
            matches = [row for row in index["packages"] if row["identity"] == identity]
            if len(matches) != 1 or matches[0]["archive_sha256"] != left["checksum"]:
                raise RefreshError(f"prior index does not attest upgraded package {identity}")
            old_row = matches[0]
            reviewed = sorted({ref["source"]["kind"] for ref in old_row["notice_references"]
                               if not ref["source"].get("member")})
            if reviewed:
                raise RefreshError(
                    f"upgraded package {identity} carries reviewed notice text(s) of kind "
                    f"{reviewed} that no crate member backs; this mechanical upgrade cannot "
                    f"carry them, and {right['name']}@{right['version']} needs its own licence review"
                )
            prefix = f"vendor/{left['name']}-{left['version']}/"
            old_files = {m.name[len(prefix):]: archive.extractfile(m).read()
                         for m in archive.getmembers() if m.isfile() and m.name.startswith(prefix)}
            checks = json.loads(old_files.pop(".cargo-checksum.json"))
            if (checks["package"] != left["checksum"]
                    or checks["files"] != {name: sha256_bytes(data) for name, data in old_files.items()}):
                raise RefreshError(f"prior upgraded package fails vendor checksums: {identity}")
            old_manifest = tomllib.loads(old_files["Cargo.toml"].decode())["package"]
            if ((old_manifest["name"], old_manifest["version"]) != (left["name"], left["version"])
                    or old_manifest.get("license") != old_row["license_expression"]):
                raise RefreshError(f"prior upgraded package manifest differs from its index: {identity}")
            acquire_registry_upgrade(right, vendor, fetch)
            directory = vendor / f"{right['name']}-{right['version']}"
            metadata = vendored_package_metadata(vendor, [right])
            manifest = metadata["packages"][0]
            # The roots crate's data licence is allowed only on this identity-preserving path.
            expression = manifest.get("license")
            if expression != old_row["license_expression"]:
                raise RefreshError(f"upgraded package licence expression changed: {identity}")
            if expression != "CDLA-Permissive-2.0":
                # The expression is already attested and identical. Check its
                # base licences without treating this known exception as one;
                # keep the original expression in the generated index row.
                base_expression = re.sub(r"\bWITH\s+LLVM-exception\b", "", expression or "")
                require_permissive_additions(
                    {"packages": [{**manifest, "license": base_expression}]}, [right]
                )
            new_files = {p.relative_to(directory).as_posix(): p.read_bytes()
                         for p in directory.rglob("*") if p.is_file()}
            removed_sources = frozenset(
                member for name, version, member in notice_source_removals
                if (name, version) == (right["name"], right["version"])
            )
            old_row = reviewed_notice_source_removal(old_row, old_files, new_files, removed_sources)

            def licence_files(files: dict[str, bytes], package: dict[str, Any]) -> dict[str, bytes]:
                selected = {name: data for name, data in files.items()
                            if Path(name).name.upper().startswith(LICENSE_FILE_PREFIXES)}
                declared = package.get("license-file")
                if declared:
                    if declared not in files:
                        raise RefreshError(f"declared licence file absent: {identity}: {declared}")
                    selected[declared] = files[declared]
                return selected

            retained_files = {name: data for name, data in old_files.items() if name not in removed_sources}
            if licence_files(retained_files, old_manifest) != licence_files(new_files, manifest):
                raise RefreshError(f"upgraded package licence/notice texts changed: {identity}")
            generated, acquired, _texts = added_package_rows(
                [right], {(right["name"], right["version"]): manifest}, vendor,
                frozenset({(right["name"], right["version"])}) if old_row["windows_notice_population"] else frozenset(),
                fetch,
            )
            row = generated[0]
            row["notice_references"] = sorted(
                row["notice_references"] + source_header_references(
                    old_row,
                    # Deleted unindexed sources carry no retained attribution;
                    # check every surviving and newly introduced source even
                    # when the review removed the last indexed header.
                    {name: data for name, data in retained_files.items() if name in new_files}
                    if removed_sources else old_files,
                    new_files, right, check_copyrights=bool(removed_sources),
                ),
                key=lambda reference: reference["source"].get("member", ""),
            )
            def references(package: dict[str, Any]) -> list[tuple[str, str, int]]:
                return sorted((ref["source"].get("member", ""), ref["sha256"], ref["bytes"])
                              for ref in package["notice_references"])
            if not references(old_row) or references(old_row) != references(row):
                raise RefreshError(f"upgraded package indexed notice texts changed or absent: {identity}")
            for reference in old_row["notice_references"]:
                if reference["source"]["kind"] == "cargo-registry-archive" and "byte_end_exclusive" not in reference:
                    raw = old_files.get(reference["source"].get("member"))
                    if raw is None or len(raw) != reference["bytes"] or sha256_bytes(raw) != reference["sha256"]:
                        raise RefreshError(f"prior indexed notice does not match acquired source: {identity}")
            rows.append(row)
            members.update(acquired)
    return rows, members


def promote_notice_rows(
    prior_archive: Path, rows: list[dict[str, Any]],
    standard_apache: frozenset[tuple[str, str]] = frozenset(),
    fetch: Any = http_fetch,
    canonical: dict[tuple[str, str], tuple[str, str] | None] | None = None,
) -> tuple[list[dict[str, Any]], dict[str, bytes]]:
    canonical = canonical or {}
    promoted, texts = [], {}
    with tarfile.open(prior_archive, "r:gz") as archive:
        members = archive.getnames()
        for row in rows:
            prefix = f"vendor/{row['name']}-{row['version']}/"
            package = tomllib.loads(archive.extractfile(prefix + "Cargo.toml").read().decode())["package"]
            package["source"] = row["source"]
            if (package["name"], package["version"], package.get("license")) != (
                row["name"], row["version"], row["license_expression"]
            ):
                raise RefreshError("promotion manifest does not match the acquired index row")
            require_permissive_additions(
                {"packages": [package]}, [row],
                elect_permissive=frozenset({(row["name"], row["version"])}),
            )
            references = []
            for reference in row["notice_references"]:
                source = reference["source"]
                member = source["member"]
                if source["kind"] != "cargo-registry-archive" or Path(member).name != member:
                    raise RefreshError("promotion notice must name a top-level crate archive member")
                data = archive.extractfile(prefix + member).read()
                if sha256_bytes(data) != reference["sha256"] or len(data) != reference["bytes"]:
                    raise RefreshError("promotion notice does not match the acquired source text")
                references.append((reference, data))
            if (row["name"], row["version"]) in standard_apache:
                has_notice = any(
                    member.startswith(prefix)
                    and Path(member).name.upper().startswith(LICENSE_FILE_PREFIXES)
                    for member in members
                )
                references = [
                    standard_apache_reference(package, bool(references) or has_notice, fetch)
                ]
            elif (row["name"], row["version"]) in canonical:
                if references:
                    raise RefreshError(
                        f"{row['name']} {row['version']} publishes a licence text; "
                        "a canonical text is not needed"
                    )
                files = {
                    member.name[len(prefix):]: archive.extractfile(member).read(PREBUILT_SIGNATURE_BYTES)
                    for member in archive.getmembers()
                    if member.isfile() and member.name.startswith(prefix)
                }
                references = [canonical_licence_reference(
                    package, files, row.get("vcs", {}),
                    canonical[(row["name"], row["version"])], fetch,
                )]
            elif not references:
                references = pinned_upstream_licence_references(
                    row["name"], package.get("repository"), row.get("vcs", {}), fetch
                )
            if not references:
                raise RefreshError("promotion has no acquired licence texts")
            new_row = copy.deepcopy(row)
            new_row["notice_references"] = [reference for reference, _ in references]
            new_row["notice_status"] = "texts-acquired"
            new_row["windows_notice_population"] = True
            promoted.append(new_row)
            for reference, data in references:
                texts[reference["sha256"]] = data
    return promoted, texts


def removed_index_identities(
    index: dict[str, Any],
    removed: list[dict[str, Any]],
    lost: frozenset[str],
    committed_texts: set[str],
    text_removals: frozenset[str] = frozenset(),
    departed: frozenset[str] = frozenset(),
) -> set[str]:
    """The committed index rows a registry removal drops, after proving them.

    `departed` names (normalized) surviving rows the removal takes out of the
    notice population: each must be exactly one row now in the population,
    and its references no longer keep a text in NOTICES.

    Each removed package must have exactly one row, flagged in the notice
    population exactly when it left the Windows notice closure, and dropping
    the rows must leave every committed notice text referenced by a surviving
    population row or path dependency -- so the NOTICES file stays as it is --
    except texts named in `text_removals`. A named text must be exactly one the
    removal orphans: it leaves NOTICES because nothing shipped carries it any
    more, and naming it is the review that it should go.
    """
    identities = {f"{row['name']}@{row['version']} ({row['source']})" for row in removed}
    for identity in sorted(identities):
        rows = [p for p in index["packages"] if p["identity"] == identity]
        if len(rows) != 1:
            raise RefreshError(
                f"expected exactly one committed index row for {identity}, found {len(rows)}"
            )
        if rows[0]["windows_notice_population"] != (normalize_identity(identity) in lost):
            raise RefreshError(
                f"the committed index's notice population flag for {identity} "
                "does not match the recovered Windows notice closure"
            )

    for identity in sorted(departed):
        rows = [p for p in index["packages"] if normalize_identity(p["identity"]) == identity]
        if len(rows) != 1 or rows[0]["identity"] in identities:
            raise RefreshError(
                f"expected exactly one surviving committed index row for {identity}, found {len(rows)}"
            )
        if rows[0]["windows_notice_population"] is not True:
            raise RefreshError(
                f"{identity} is named as leaving the notice closure but the committed "
                "index does not have it in the notice population"
            )

    def referenced(rows: list[dict[str, Any]]) -> set[str]:
        return {
            reference["sha256"]
            for row in rows
            if row["windows_notice_population"]
            for reference in row["notice_references"]
        }

    surviving = [
        p for p in index["packages"]
        if p["identity"] not in identities and normalize_identity(p["identity"]) not in departed
    ]
    orphaned = sorted(
        (
            referenced(index["packages"])
            - referenced(surviving)
            - referenced(index.get("path_dependencies", []))
        )
        & committed_texts
    )
    unnamed = sorted(set(orphaned) - text_removals)
    if unnamed:
        raise RefreshError(
            f"a removal leaves notice text(s) {unnamed} referenced by no "
            "surviving package. Name each with --admit-notice-text-removal "
            "after reviewing that nothing shipped still needs it; an unnamed "
            "orphan refuses."
        )
    stale = sorted(text_removals - set(orphaned))
    if stale:
        raise RefreshError(
            f"notice text(s) {stale} named for removal are not orphaned by this "
            "removal; refusing a review that does not describe it"
        )
    return identities


NOTICES_HEADER = b"Rust dependency notices\n\n"


def render_notices(texts: dict[str, bytes]) -> tuple[bytes, list[dict[str, Any]]]:
    """The NOTICES file for a set of texts, and its `notice_texts` index.

    One block per distinct text, ordered by digest: a `SHA-256:` line, a blank
    line, the text's bytes exactly, and a blank line.
    """
    rendered = bytearray(NOTICES_HEADER)
    index = []
    for digest, data in sorted(texts.items()):
        if sha256_bytes(data) != digest:
            raise RefreshError(f"notice text does not hash to {digest}")
        rendered += f"SHA-256: {digest}\n\n".encode()
        start = len(rendered)
        rendered += data
        index.append(
            {
                "byte_end_exclusive": len(rendered),
                "byte_start_inclusive": start,
                "bytes": len(data),
                "sha256": digest,
            }
        )
        rendered += b"\n\n"
    return bytes(rendered), index


def parse_text_removals(values: list[str]) -> frozenset[str]:
    for value in values:
        if not re.fullmatch(r"[0-9a-f]{64}", value):
            raise SystemExit(f"--admit-notice-text-removal takes a lowercase SHA-256, not {value!r}")
    return frozenset(values)


def parse_notice_source_removals(values: list[str]) -> frozenset[tuple[str, str, str]]:
    result = set()
    for value in values:
        identity, separator, member = value.partition(":")
        if (not separator or not member or Path(member).is_absolute()
                or ".." in Path(member).parts or member != Path(member).as_posix()):
            raise SystemExit(f"--admit-removed-notice-source takes NAME@VERSION:MEMBER, not {value!r}")
        name, version = next(iter(parse_admissions([identity])))
        result.add((name, version, member))
    return frozenset(result)


def parse_admissions(values: list[str]) -> frozenset[tuple[str, str]]:
    """`NAME@VERSION` operands of `--admit-closure-addition`."""
    admitted = set()
    for value in values:
        name, separator, version = value.partition("@")
        if not separator or not name or not version or "@" in version:
            raise RefreshError(
                f"admission flags take NAME@VERSION, not {value!r}"
            )
        admitted.add((name, version))
    return frozenset(admitted)


def vendored_tree_files(directory: Path) -> dict[str, bytes]:
    """Every regular file under a vendored path dependency, by relative POSIX path."""
    if not directory.is_dir():
        raise RefreshError(f"vendored path dependency tree {directory} is missing")
    files: dict[str, bytes] = {}
    for path in sorted(directory.rglob("*")):
        if path.is_symlink() or not (path.is_dir() or path.is_file()):
            raise RefreshError(f"vendored path dependency member is not a regular file: {path}")
        if path.is_file():
            files[path.relative_to(directory).as_posix()] = path.read_bytes()
    return files


def vendored_tree_sha256(files: dict[str, bytes]) -> str:
    """The patched-tree digest the distribution notices and the producer bind (ORIGIN.toml excluded)."""
    hasher = hashlib.sha256()
    for relative in sorted(files):
        if relative == "ORIGIN.toml":
            continue
        data = files[relative]
        hasher.update(relative.encode())
        hasher.update(b"\x00")
        hasher.update(len(data).to_bytes(8, "little"))
        hasher.update(data)
    return hasher.hexdigest()


def tracked_path_dependency_rows(index: dict[str, Any]) -> list[dict[str, Any]]:
    """Every `path_dependencies` row whose vendored tree digest is bound in the index."""
    rows: list[dict[str, Any]] = []
    seen_identities: set[str] = set()
    trees = index.get("path_dependency_trees")
    for row in index.get("path_dependencies", []):
        source = row.get("source")
        if "patched_tree_sha256" not in row:
            if isinstance(source, str) and source.startswith("path+"):
                label = row.get("identity") or row.get("name") or source
                raise RefreshError(f"path dependency {label} is missing patched_tree_sha256")
            continue
        identity = row.get("identity")
        name = row.get("name")
        version = row.get("version")
        if (
            not isinstance(identity, str)
            or not identity
            or not isinstance(name, str)
            or not name
            or not isinstance(version, str)
            or not version
        ):
            raise RefreshError(f"path dependency row has invalid identity metadata: {row!r}")
        if identity in seen_identities:
            raise RefreshError(f"duplicate path dependency identity in index: {identity}")
        seen_identities.add(identity)
        expected = row["patched_tree_sha256"]
        prefix = row.get("source_tree_member")
        if (
            not isinstance(expected, str)
            or not expected
            or not isinstance(source, str)
            or not source.startswith("path+")
            or not isinstance(prefix, str)
            or not prefix.endswith("/")
            or prefix.startswith("/")
            or ".." in PurePosixPath(prefix).parts
        ):
            raise RefreshError(f"path dependency {identity} has no vendored tree to compare")
        if not isinstance(trees, dict) or trees.get(identity) != expected:
            recorded = trees.get(identity) if isinstance(trees, dict) else None
            raise RefreshError(
                f"committed index path_dependency_trees for {identity} records {recorded!r}, "
                f"not patched_tree_sha256 {expected}"
            )
        rows.append(row)
    if trees is not None:
        if not isinstance(trees, dict):
            raise RefreshError("committed index path_dependency_trees is not an object")
        orphans = sorted(set(trees) - seen_identities)
        if orphans:
            raise RefreshError(
                f"committed index path_dependency_trees names untracked identities: {orphans}"
            )
    sorted_prefixes = sorted((row["source_tree_member"], row["identity"]) for row in rows)
    for (prev_prefix, prev_id), (curr_prefix, curr_id) in zip(sorted_prefixes, sorted_prefixes[1:]):
        if curr_prefix.startswith(prev_prefix):
            raise RefreshError(
                f"overlapping source_tree_member prefixes: {prev_prefix} ({prev_id}) "
                f"and {curr_prefix} ({curr_id})"
            )
    return rows


def verify_prior_path_dependency_trees(
    prior_archive_path: Path, rows: list[dict[str, Any]]
) -> dict[str, dict[str, bytes]]:
    """Read and verify every tracked `path+` tree inside `--prior-archive` against the index."""
    if not rows:
        return {}
    collected: dict[str, dict[str, bytes]] = {row["identity"]: {} for row in rows}
    prefixes = [
        (row["identity"], row["source_tree_member"], row["source_tree_member"].rstrip("/"))
        for row in rows
    ]
    with tarfile.open(prior_archive_path, "r:gz") as tar:
        for member in tar:
            for identity, prefix, bare in prefixes:
                if member.name == bare:
                    if not member.isdir():
                        raise RefreshError(
                            f"prior archive member {member.name} at {prefix} for {identity} "
                            "is not a directory"
                        )
                    continue
                if not member.name.startswith(prefix):
                    continue
                if not (member.isfile() or member.isdir()):
                    raise RefreshError(
                        f"prior archive member {member.name} under {prefix} for {identity} "
                        "is not a regular file or directory"
                    )
                if member.isfile():
                    relative = member.name[len(prefix):]
                    if not relative or relative in collected[identity]:
                        raise RefreshError(
                            f"prior archive carries duplicate or empty member {member.name} "
                            f"under {prefix} for {identity}"
                        )
                    extracted = tar.extractfile(member)
                    if extracted is None:
                        raise RefreshError(
                            f"cannot read prior archive member {member.name} "
                            f"under {prefix} for {identity}"
                        )
                    collected[identity][relative] = extracted.read()
    for row in rows:
        identity = row["identity"]
        prefix = row["source_tree_member"]
        expected = row["patched_tree_sha256"]
        old_files = collected[identity]
        if not old_files:
            raise RefreshError(
                f"the prior archive carries no {prefix} tree for {identity} "
                f"(committed index patched_tree_sha256 {expected})"
            )
        actual = vendored_tree_sha256(old_files)
        if actual != expected:
            raise RefreshError(
                f"the prior archive's {prefix} tree for {identity} has digest {actual}, "
                f"not the committed index's patched_tree_sha256 {expected}"
            )
    return collected


def path_dependency_tree_moves(
    repo: Path, index: dict[str, Any], admitted: frozenset[tuple[str, str]]
) -> list[tuple[dict[str, Any], str, dict[str, bytes]]]:
    """(row, new tree digest, checkout files) for each vendored path dependency whose tree moved.

    A move is carried only by name, and a named tree must actually have moved."""
    moves = []
    seen = set()
    for row in tracked_path_dependency_rows(index):
        key = (row["name"], row["version"])
        seen.add(key)
        source = row["source"]
        relative = Path(source[len("path+"):])
        if relative.is_absolute() or ".." in relative.parts:
            raise RefreshError(f"unsafe path dependency source: {source}")
        files = vendored_tree_files(repo / relative)
        digest = vendored_tree_sha256(files)
        if digest == row["patched_tree_sha256"]:
            if key in admitted:
                raise RefreshError(
                    f"{row['name']}@{row['version']} is named as a moved tree, but its tree is unchanged"
                )
            continue
        if key not in admitted:
            raise RefreshError(
                f"the vendored tree {relative} moved ({row['patched_tree_sha256'][:12]} -> {digest[:12]}); "
                f"review it, then name it with --admit-path-dependency-tree {row['name']}@{row['version']}"
            )
        manifest = tomllib.loads(files.get("Cargo.toml", b"").decode())
        if (manifest.get("package") or {}).get("name") != row["name"] or (
            manifest.get("package") or {}
        ).get("version") != row["version"]:
            raise RefreshError(
                f"the vendored {relative}/Cargo.toml no longer names {row['name']} {row['version']}"
            )
        # The tree records the digest it was reviewed at (the producer checks the same); a stray or
        # unreviewed file in the checkout fails here instead of being packaged.
        recorded = tomllib.loads(files.get("ORIGIN.toml", b"").decode()).get("patched_tree_sha256")
        if recorded != digest:
            raise RefreshError(
                f"{relative}/ORIGIN.toml records patched_tree_sha256 {str(recorded)[:12]}, but the checkout's "
                f"tree is {digest[:12]}: the tree is not the one its ORIGIN.toml was written for"
            )
        moves.append((row, digest, files))
    unknown = admitted - seen
    if unknown:
        raise RefreshError(f"no vendored path dependency is named {sorted(unknown)}")
    return moves


def added_path_dependencies(
    repo: Path, unlisted: dict[str, str], admitted: frozenset[tuple[str, str]]
) -> list[tuple[dict[str, Any], dict[str, bytes]]]:
    """The new index row and the checkout's files of each changed package that Windows newly reaches."""
    named = {f"{name}@{version}" for name, version in admitted}
    if unnamed := sorted(set(unlisted) - named):
        raise RefreshError(unlisted_message(unnamed))
    if needless := sorted(named - set(unlisted)):
        raise RefreshError(
            f"package(s) named as added path dependencies {needless} aren't changed packages that "
            "Windows newly reaches; refusing a review that does not describe this lock"
        )
    added = []
    for name, version in sorted(admitted):
        relative = f"core/vendor/{name}"
        built_from = unlisted[f"{name}@{version}"]
        if Path(built_from).resolve() != (repo / relative / "Cargo.toml").resolve():
            raise RefreshError(f"{name} {version} is built from {built_from}, not from {relative}")
        files = vendored_tree_files(repo / relative)
        digest = vendored_tree_sha256(files)
        manifest = tomllib.loads(files.get("Cargo.toml", b"").decode()).get("package") or {}
        if (manifest.get("name"), manifest.get("version")) != (name, version):
            raise RefreshError(f"{relative}/Cargo.toml doesn't name {name} {version}")
        recorded = tomllib.loads(files.get("ORIGIN.toml", b"").decode()).get("patched_tree_sha256")
        if recorded != digest:
            raise RefreshError(
                f"{relative}/ORIGIN.toml records patched_tree_sha256 {str(recorded)[:12]}, but the checkout's "
                f"tree is {digest[:12]}: the tree is not the one its ORIGIN.toml was written for"
            )
        ids = licence_ids(manifest.get("license"))
        if not ids or not ids <= PERMISSIVE_LICENSE_IDS:
            raise RefreshError(f"{relative} declares {manifest.get('license')!r}, which isn't wholly permissive")
        texts = licence_members(files)
        if not texts:
            raise RefreshError(f"{relative} holds no licence text")
        added.append((
            {
                "identity": f"{name}@{version} (path+{relative})",
                "license_expression": manifest["license"],
                "name": name,
                "notice_references": [
                    {
                        "bytes": len(files[member]),
                        "sha256": sha256_bytes(files[member]),
                        "source": {"kind": "shipped-license", "member": member, "path": f"{relative}/{member}"},
                    }
                    for member in texts
                ],
                "patched_tree_sha256": digest,
                "source": f"path+{relative}",
                "source_tree_member": f"path-dependencies/{name}/",
                "version": version,
                "windows_notice_population": True,
            },
            files,
        ))
    return added


def path_dependency_tree_substitutions(
    prior_archive_path: Path,
    moves: list[tuple[dict[str, Any], str, dict[str, bytes]]],
    *,
    prior_trees: dict[str, dict[str, bytes]] | None = None,
) -> tuple[dict[str, bytes], set[str], list[dict[str, Any]]]:
    """Archive substitutions and member removals that make each moved tree the checkout's, and a report row each."""
    if not moves:
        return {}, set(), []
    if prior_trees is None:
        prior_trees = verify_prior_path_dependency_trees(
            prior_archive_path, [row for row, _, _ in moves]
        )
    substitutions: dict[str, bytes] = {}
    removed: set[str] = set()
    report = []
    for row, digest, files in moves:
        prefix = row["source_tree_member"]
        old = prior_trees[row["identity"]]
        for reference in row["notice_references"]:
            member = reference["source"].get("member")
            if not member or member not in old or old.get(member) != files.get(member):
                raise RefreshError(
                    f"the moved {prefix} tree changes its licence member {member}; "
                    "that needs a licence review and regenerated notices, not a tree move"
                )
        texts = {reference["source"]["member"] for reference in row["notice_references"]}
        if more := sorted(set(licence_members(files)) - texts):
            raise RefreshError(
                f"the moved {prefix} tree has licence member(s) {more} that its row doesn't; "
                "that needs a licence review and regenerated notices, not a tree move"
            )
        changed = sorted(r for r in files if old.get(r) != files[r])
        gone = sorted(set(old) - set(files))
        substitutions.update({prefix + r: files[r] for r in changed})
        removed.update(prefix + r for r in gone)
        report.append({
            "identity": row["identity"],
            "from_tree_sha256": row["patched_tree_sha256"],
            "to_tree_sha256": digest,
            "substituted_members": [r for r in changed if r in old],
            "added_members": [r for r in changed if r not in old],
            "removed_members": gone,
        })
    return substitutions, removed, report


def refresh(
    repo: Path,
    prior_archive_path: Path,
    prior_metadata_path: Path | None,
    out_dir: Path,
    vendor_dir: Path | None = None,
    admissions: frozenset[tuple[str, str]] = frozenset(),
    promotions: frozenset[tuple[str, str]] = frozenset(),
    standard_apache: frozenset[tuple[str, str]] = frozenset(),
    removals: frozenset[tuple[str, str]] = frozenset(),
    text_removals: frozenset[str] = frozenset(),
    notice_source_removals: frozenset[tuple[str, str, str]] = frozenset(),
    departures: frozenset[tuple[str, str]] = frozenset(),
    path_tree_admissions: frozenset[tuple[str, str]] = frozenset(),
    path_additions: frozenset[tuple[str, str]] = frozenset(),
    licence_elections: frozenset[tuple[str, str]] = frozenset(),
    canonical_texts: dict[tuple[str, str], tuple[str, str] | None] | None = None,
) -> dict[str, Any]:
    canonical_texts = canonical_texts or {}
    for name, version in sorted(canonical_texts):
        if (name, version) not in promotions:
            raise RefreshError(
                f"canonical licence text admission {name}@{version} is not an admitted closure promotion"
            )
        if (name, version) in standard_apache:
            raise RefreshError(
                f"canonical licence text admission {name}@{version} is also named for the standard Apache text"
            )
    old = load_index(repo)
    tracked_path_rows = tracked_path_dependency_rows(old)

    notices = (repo / NOTICES_RELATIVE_PATH).read_bytes()
    if sha256_bytes(notices) != old["notices_sha256"]:
        raise RefreshError(
            f"{NOTICES_RELATIVE_PATH} does not match the committed index's "
            "notices_sha256 -- it was edited out of band"
        )

    companion = old["dependency_source_companion"]
    if (
        sha256_file(prior_archive_path) != companion["sha256"]
        or prior_archive_path.stat().st_size != companion["bytes"]
    ):
        raise RefreshError(
            "--prior-archive does not match the committed dependency_source_companion "
            f"({companion['filename']}, {companion['bytes']} bytes, sha256 "
            f"{companion['sha256']})"
        )

    lock_bytes = (repo / LOCK_RELATIVE_PATH).read_bytes()
    lock_hash = sha256_bytes(lock_bytes)

    with tarfile.open(prior_archive_path, "r:gz") as tar:
        prior_lock_bytes = tar.extractfile("Cargo.lock").read()
    if sha256_bytes(prior_lock_bytes) != old["cargo_lock_sha256"]:
        raise RefreshError(
            "the prior archive's own Cargo.lock does not match the committed "
            "index's cargo_lock_sha256"
        )

    # Verify every tracked path dependency tree in the prior archive before
    # classifying checkout moves or writing output, so a hand-edited index
    # cannot silently carry stale archive bytes when the checkout looks unmoved.
    prior_path_trees = verify_prior_path_dependency_trees(prior_archive_path, tracked_path_rows)
    tree_moves = path_dependency_tree_moves(repo, old, path_tree_admissions)
    tree_substitutions, tree_removed, tree_report = path_dependency_tree_substitutions(
        prior_archive_path, tree_moves, prior_trees=prior_path_trees
    )

    old_lock = tomllib.loads(prior_lock_bytes.decode())
    new_lock = tomllib.loads(lock_bytes.decode())

    old_external = [p for p in old_lock["package"] if p.get("source")]
    new_external = [p for p in new_lock["package"] if p.get("source")]

    if external_population_sha256(old_external) != old["population"]["source_sha256"]:
        raise RefreshError(
            "the committed index's population.source_sha256 does not match the "
            "external package population recovered from --prior-archive's own "
            "Cargo.lock -- it was edited out of band"
        )

    # A move that names both in-closure additions and in-closure removals was
    # reviewed as both; only then may the two halves ride one lock move, each
    # still proven by the checks that apply to it alone.
    reviewed_mixed = bool(admissions) and bool(removals)
    upgrades = split_registry_upgrades(old_external, new_external, allow_disjoint=reviewed_mixed)
    upgrade_old = {(row["name"], row["version"]) for row, _ in upgrades}
    upgrade_new = {(row["name"], row["version"]) for _, row in upgrades}
    if any((name, version) not in upgrade_new for name, version, _ in notice_source_removals):
        raise RefreshError("removed notice source must name a registry upgrade's new version")
    surviving_external, removed_external = split_registry_removals(
        [row for row in old_external if (row["name"], row["version"]) not in upgrade_old],
        [row for row in new_external if (row["name"], row["version"]) not in upgrade_new],
        frozenset(p["name"] for p in new_lock["package"] if not p.get("source")),
        allow_additions=reviewed_mixed,
    )
    moved_git, added_external = classify_external_delta(
        surviving_external,
        [row for row in new_external if (row["name"], row["version"]) not in upgrade_new],
    )
    # Registry additions may ride with upgrades: the upgrades still pass every
    # upgrade check, the additions every addition check, and the closure check
    # below compares each upgraded version as its predecessor.
    if upgrades and (moved_git or removed_external or promotions or standard_apache or removals):
        raise RefreshError("registry upgrades cannot mix git moves, removals, promotions or closure removals")
    if removed_external and promotions:
        raise RefreshError(
            "the lock removes registry packages and also promotes a package; "
            "this script attests a removal only on its own or with a git pin move"
        )
    if departures and (upgrades or not removals):
        raise RefreshError(
            "a surviving package leaves the notice closure by name only alongside "
            "the registry removal that takes it out, and never with an upgrade"
        )
    departed_rows = [
        row for row in old_external
        if (row["name"], row["version"]) in departures
    ]
    if {(row["name"], row["version"]) for row in departed_rows} != departures or any(
        not row.get("source", "").startswith("registry+")
        or not row.get("checksum")
        or not any(
            (p["name"], p["version"], p["source"], p.get("checksum"))
            == (row["name"], row["version"], row["source"], row["checksum"])
            for p in new_external
        )
        for row in departed_rows
    ):
        raise RefreshError(
            "packages named as leaving the closure must be unchanged checksummed "
            "registry packages this lock keeps"
        )
    removed_ids = frozenset(
        (p["name"], p["version"], p["source"]) for p in removed_external
    )
    not_removed = sorted(
        f"{name}@{version}"
        for name, version in removals
        if not any((p["name"], p["version"]) == (name, version) for p in removed_external)
    )
    if not_removed:
        raise RefreshError(
            f"package(s) named for removal {not_removed} are not registry "
            "removals in this lock; refusing a review that does not describe it"
        )
    added_ids = frozenset(
        (p["name"], p["version"], p["source"]) for p in added_external
    )
    existing_new_external = [
        p for p in new_external if (p["name"], p["version"], p["source"]) not in added_ids
    ]
    not_added = sorted(
        f"{name}@{version}"
        for name, version in admissions
        if not any((p["name"], p["version"]) == (name, version) for p in added_external)
    )
    if not_added:
        raise RefreshError(
            f"package(s) named for admission {not_added} are not registry "
            "additions in this lock; refusing a review that does not describe it"
        )
    if licence_elections & admissions:
        raise RefreshError(
            "a package named for closure addition already elects its licence; "
            f"name {sorted(f'{n}@{v}' for n, v in licence_elections & admissions)} once"
        )
    not_elected = sorted(
        f"{name}@{version}"
        for name, version in licence_elections
        if not any((p["name"], p["version"]) == (name, version) for p in added_external)
    )
    if not_elected:
        raise RefreshError(
            f"package(s) named for licence election {not_elected} are not registry "
            "additions in this lock; refusing a review that does not describe it"
        )

    if not standard_apache <= promotions | admissions:
        raise RefreshError(
            "standard licence review must name an admitted closure promotion or addition"
        )
    promotion_rows = [
        row for row in old["packages"]
        if (row["name"], row["version"]) in promotions
    ]
    if {(row["name"], row["version"]) for row in promotion_rows} != promotions or any(
        row["windows_notice_population"]
        or not row["source"].startswith("registry+")
        or not any(
            (p["name"], p["version"], p["source"], p.get("checksum"))
            == (row["name"], row["version"], row["source"], row["archive_sha256"])
            for p in existing_new_external
        )
        for row in promotion_rows
    ):
        raise RefreshError("promotions must name unchanged registry packages outside the prior notice closure")

    workspace_delta = workspace_version_or_existing_dependency_edge_delta(
        old_lock,
        new_lock,
        external_unchanged=old_external == existing_new_external,
        added=added_ids | frozenset((p["name"], p["version"], p["source"]) for _, p in upgrades),
        declared_workspace=declared_workspace_crates(repo)
        | vendored_crates_outside_windows(repo, new_lock),
        removed=removed_ids | frozenset((p["name"], p["version"], p["source"]) for p, _ in upgrades),
        moved_git={
            (old_row["name"], old_row["version"], old_row["source"]):
            (new_row["name"], new_row["version"], new_row["source"])
            for old_row, new_row in moved_git
        },
    )
    added_workspace = frozenset(
        change.removeprefix("added:")
        for change in workspace_delta
        if change.startswith("added:")
    )

    old_graph = load_prior_graph(prior_archive_path, prior_metadata_path)
    new_meta = query_cargo_metadata(repo)
    new_graph = normalize_graph(new_meta)
    roots = windows_roots(repo)
    added_path_rows = added_path_dependencies(
        repo,
        unlisted_path_dependencies(new_meta, roots, declared_workspace_crates(repo), old),
        path_additions,
    )

    def added_identity(row: dict[str, Any]) -> str:
        return normalize_identity(f"{row['name']}@{row['version']} ({row['source']})")

    upgrade_forward = {added_identity(left): added_identity(right) for left, right in upgrades}
    upgrade_backward = {right: left for left, right in upgrade_forward.items()}
    gained = require_explained_notice_closure(
        old_graph,
        replace_graph_identities(new_graph, upgrade_backward),
        roots,
        added=frozenset(added_identity(row) for row in added_external),
        admitted=frozenset(
            added_identity(row)
            for row in added_external
            if (row["name"], row["version"]) in admissions
        ),
        added_workspace=added_workspace,
        promoted=frozenset(added_identity(row) for row in promotion_rows),
        removed=frozenset(added_identity(row) for row in removed_external),
        admitted_removals=frozenset(
            added_identity(row)
            for row in removed_external
            if (row["name"], row["version"]) in removals
        ),
        departed=frozenset(added_identity(row) for row in departed_rows),
    )
    # The closure check above proved the closure lost exactly the named
    # removals, so they are the population rows that go.
    lost = frozenset(
        added_identity(row)
        for row in removed_external
        if (row["name"], row["version"]) in removals
    )
    departed = frozenset(added_identity(row) for row in departed_rows)

    selected = {
        normalize_identity(identity)
        for identity in selected_external_identities(new_meta, roots)
    }
    wanted = {
        upgrade_forward.get(normalize_identity(p["identity"]), normalize_identity(p["identity"]))
        for p in old["packages"]
        if p["windows_notice_population"]
    } - lost - departed | gained
    if selected != wanted:
        raise RefreshError(
            "the Windows notice population computed from the current lock "
            f"does not match the committed index: missing={sorted(wanted - selected)} "
            f"added={sorted(selected - wanted)}"
        )
    all_identities = {normalize_identity(p["identity"]) for p in old["packages"]} - {
        added_identity(row) for row in removed_external + [left for left, _ in upgrades]
    } | {added_identity(row) for row in added_external + [right for _, right in upgrades]}
    if not selected < all_identities:
        raise RefreshError(
            "negative control failed: the selected population is not a proper "
            "subset of the full lock -- the root/edge walk may be selecting everything"
        )

    committed_texts: dict[str, bytes] = {}
    for row in old["notice_texts"]:
        raw = notices[row["byte_start_inclusive"] : row["byte_end_exclusive"]]
        if len(raw) != row["bytes"] or sha256_bytes(raw) != row["sha256"]:
            raise RefreshError(
                "a notice text span starting at byte "
                f"{row['byte_start_inclusive']} no longer matches the committed NOTICES file"
            )
        committed_texts[row["sha256"]] = raw

    if text_removals and not removed_external:
        raise RefreshError("a notice text leaves NOTICES only with the registry removal that orphans it")
    removed_identities = removed_index_identities(
        old, removed_external, lost, set(committed_texts), text_removals, departed
    )
    upgraded_rows, upgraded_members = upgraded_package_rows(
        prior_archive_path, old, upgrades, notice_source_removals=notice_source_removals,
    )
    if notice_source_removals:
        upgraded_by_identity = {
            upgrade_backward[normalize_identity(row["identity"])]: row for row in upgraded_rows
        }
        reviewed_members = {
            (left["name"], left["version"], member)
            for left, right in upgrades for name, version, member in notice_source_removals
            if (name, version) == (right["name"], right["version"])
        }
        reviewed_texts = {
            ref["sha256"] for row in old["packages"]
            if normalize_identity(row["identity"]) in upgraded_by_identity
            for ref in row["notice_references"]
            if (row["name"], row["version"], ref["source"].get("member")) in reviewed_members
        }
        retained_references = {
            ref["sha256"]
            for row in old["packages"] + old.get("path_dependencies", [])
            if row["windows_notice_population"]
            for ref in upgraded_by_identity.get(normalize_identity(row["identity"]), row)["notice_references"]
        }
        # All other texts were proven identical; only the reviewed sources
        # can have lost references. Shared texts stay in the rendered file.
        text_removals = text_removals | ((reviewed_texts & committed_texts.keys()) - retained_references)
    if upgrades:
        regenerated, _spans = render_notices(committed_texts)
        if regenerated != notices:
            raise RefreshError("registry upgrade must regenerate byte-identical NOTICES")

    out_dir.mkdir(parents=True, exist_ok=True)
    tree_digests = [digest for _, digest, _ in tree_moves]
    tree_digests += [row["patched_tree_sha256"] for row, _ in added_path_rows]
    tree_suffix = "".join(f"-{digest[:12]}" for digest in tree_digests)
    new_archive_path = out_dir / f"windows-rust-dependencies-{lock_hash[:16]}{tree_suffix}.tar.gz"
    if new_archive_path.exists():
        raise RefreshError(f"refusing to overwrite existing {new_archive_path}")

    graph_member_payload = (
        json.dumps(
            {
                "cargo_lock_sha256": lock_hash,
                "filter_platform": FILTER_PLATFORM,
                "graph": new_graph,
            },
            indent=2,
            sort_keys=True,
        ).encode()
        + b"\n"
    )

    substitutions: dict[str, bytes] = {"Cargo.lock": lock_bytes, **upgraded_members}
    with tarfile.open(prior_archive_path, "r:gz") as tar:
        if GRAPH_MEMBER_NAME in tar.getnames():
            substitutions[GRAPH_MEMBER_NAME] = graph_member_payload
    revendored: list[dict[str, Any]] = []
    if moved_git:
        substitutions |= build_git_substitutions(
            repo, prior_archive_path, moved_git, old, vendor_dir, revendored,
            tuple(f"vendor/{row['name']}-{row['version']}/" for row in removed_external),
        )
    added_rows: list[dict[str, Any]] = []
    added_texts: dict[str, bytes] = {}
    if added_external:
        with tempfile.TemporaryDirectory(prefix="windows-rust-add-vendor-") as scratch:
            vendor_root = vendor_dir
            if vendor_root is None:
                vendor_root = Path(scratch) / "vendor"
                run_cargo_vendor(repo, vendor_root)
            added_metadata = require_permissive_additions(
                vendored_package_metadata(vendor_root, added_external),
                added_external,
                elect_permissive=admissions | licence_elections,
            )
            needless = sorted(
                f"{name}@{version}"
                for name, version in licence_elections
                if licence_ids(added_metadata[(name, version)].get("license"))
                <= PERMISSIVE_LICENSE_IDS
            )
            if needless:
                raise RefreshError(
                    f"package(s) named for licence election {needless} declare a wholly "
                    "permissive licence; refusing a review that does not describe it"
                )
            added_rows, added_members, added_texts = added_package_rows(
                added_external,
                added_metadata,
                vendor_root,
                in_closure=frozenset(
                    (row["name"], row["version"])
                    for row in added_external
                    if added_identity(row) in gained
                ),
                standard_apache=standard_apache,
            )
        collisions = sorted(set(added_members) & set(substitutions))
        if collisions:
            raise RefreshError(f"added members collide with substitutions: {collisions}")
        substitutions |= added_members

    collisions = sorted(set(tree_substitutions) & set(substitutions))
    if collisions:
        raise RefreshError(f"path dependency tree members collide with substitutions: {collisions}")
    substitutions |= tree_substitutions

    promoted_rows, promoted_texts = promote_notice_rows(
        prior_archive_path, promotion_rows, standard_apache, canonical=canonical_texts
    )
    added_texts |= promoted_texts
    if added_path_rows:
        with tarfile.open(prior_archive_path, "r:gz") as tar:
            there = tar.getnames()
    for row, files in added_path_rows:
        prefix = row["source_tree_member"]
        if any(f"{name}/".startswith(prefix) for name in there):
            raise RefreshError(f"the prior archive has members of {row['identity']} already, and no row for it")
        substitutions |= {prefix + name: data for name, data in files.items()}
        added_texts |= {
            reference["sha256"]: files[reference["source"]["member"]]
            for reference in row["notice_references"]
        }

    # A substitution whose bytes already match is not a change, and the
    # controls below are stated in terms of changes. Running this tool against
    # an unmoved lock is a legitimate smoke test and must stay a clean no-op.
    with tarfile.open(prior_archive_path, "r:gz") as tar:
        for name in list(substitutions):
            try:
                existing = tar.extractfile(name)
            except KeyError:
                continue
            if existing is not None and sha256_bytes(existing.read()) == sha256_bytes(
                substitutions[name]
            ):
                del substitutions[name]

    dropped_prefixes = tuple(
        f"vendor/{row['name']}-{row['version']}/"
        for row in removed_external + [left for left, _ in upgrades]
    )

    def dropped(name: str) -> bool:
        # tarfile strips a directory member's trailing slash.
        return name in tree_removed or bool(dropped_prefixes) and (
            name.startswith(dropped_prefixes) or f"{name}/" in dropped_prefixes
        )
    prior_members: dict[str, dict[str, Any]] = {}
    with (
        tarfile.open(prior_archive_path, "r:gz") as source,
        new_archive_path.open("xb") as raw,
        gzip.GzipFile(
            filename="", mode="wb", fileobj=raw, mtime=0, compresslevel=6
        ) as gz,
        tarfile.open(fileobj=gz, mode="w|", format=tarfile.PAX_FORMAT) as dest,
    ):
        for member in source:
            if not (member.isfile() or member.isdir()):
                raise RefreshError(f"unexpected non-regular tar member: {member.name}")
            if member.name.startswith("/") or ".." in Path(member.name).parts:
                raise RefreshError(f"unsafe tar member path: {member.name}")
            if member.name in prior_members:
                raise RefreshError(f"duplicate tar member: {member.name}")
            data = source.extractfile(member).read() if member.isfile() else None
            prior_members[member.name] = {
                "mode": member.mode,
                "size": member.size,
                "sha256": sha256_bytes(data) if data is not None else None,
            }
            if dropped(member.name):
                if member.name in substitutions:
                    raise RefreshError(
                        f"a substitution targets a removed package's member: {member.name}"
                    )
                continue
            replacement = substitutions.get(member.name)
            if replacement is not None:
                if data is None:
                    raise RefreshError(
                        f"cannot substitute the non-file member {member.name}"
                    )
                data = replacement
                member.size = len(replacement)
            dest.addfile(member, io.BytesIO(data) if data is not None else None)

        # Substituted when the prior archive already carries it, appended only
        # the first time. ⛔ Appending unconditionally writes a second member
        # under the same name on every run after the first, which reads back as
        # whichever copy the reader happens to keep.
        if GRAPH_MEMBER_NAME not in prior_members:
            graph_info = tarfile.TarInfo(GRAPH_MEMBER_NAME)
            graph_info.size = len(graph_member_payload)
            graph_info.mtime = 0
            dest.addfile(graph_info, io.BytesIO(graph_member_payload))

        for name in sorted(set(substitutions) - set(prior_members)):
            if name == GRAPH_MEMBER_NAME:
                continue
            if name.startswith("/") or ".." in Path(name).parts:
                raise RefreshError(f"unsafe tar member path: {name}")
            info = tarfile.TarInfo(name)
            info.size = len(substitutions[name])
            info.mtime = 0
            info.mode = 0o644
            dest.addfile(info, io.BytesIO(substitutions[name]))

    observed: dict[str, dict[str, Any]] = {}
    vendor_manifests: dict[str, bytes] = {}
    with tarfile.open(new_archive_path, "r:gz") as tar:
        for member in tar:
            data = tar.extractfile(member).read() if member.isfile() else None
            observed[member.name] = {
                "mode": member.mode,
                "size": member.size,
                "sha256": sha256_bytes(data) if data is not None else None,
            }
            if (data is not None and member.name.startswith("vendor/")
                    and Path(member.name).name in {".cargo-checksum.json", "Cargo.toml"}):
                vendor_manifests[member.name] = data

    expected_dropped = {
        name
        for name in prior_members
        if dropped(name)
    }
    if tree_removed - set(prior_members):
        raise RefreshError(f"tree removals name members the prior archive does not carry: {sorted(tree_removed - set(prior_members))}")
    absent = sorted(
        prefix for prefix in dropped_prefixes
        if prefix + ".cargo-checksum.json" not in prior_members
    )
    if absent:
        raise RefreshError(
            f"the prior archive does not vendor the removed package(s) {absent}"
        )
    removed = set(prior_members) - set(observed)
    if removed != expected_dropped:
        raise RefreshError(
            "the refresh dropped members that must be preserved, or kept a "
            "removed package's members: "
            f"{sorted(removed ^ expected_dropped)[:10]}"
        )
    added = set(observed) - set(prior_members)
    expected_added = set(substitutions) - set(prior_members)
    if GRAPH_MEMBER_NAME not in prior_members:
        expected_added.add(GRAPH_MEMBER_NAME)
    unexpected_added = added - expected_added
    if unexpected_added:
        raise RefreshError(
            f"the refresh added unexpected members: {sorted(unexpected_added)}"
        )
    missing_added = expected_added - added
    if missing_added:
        raise RefreshError(
            "substitutions were computed for members the prior archive does not "
            f"carry, so they were dropped: {sorted(missing_added)}"
        )
    changed = sorted(
        name
        for name in observed
        if name in prior_members and observed[name] != prior_members[name]
    )
    unexpected = sorted(set(changed) - set(substitutions))
    if unexpected:
        raise RefreshError(
            f"the refresh changed members it was not substituting: {unexpected}"
        )
    missed = sorted((set(substitutions) & set(prior_members)) - set(changed))
    if missed:
        raise RefreshError(
            "members were substituted but came out byte-identical, so the "
            f"substitution did not take: {missed}"
        )
    if observed["Cargo.lock"]["sha256"] != lock_hash:
        raise RefreshError(
            "the new archive's Cargo.lock does not match the current lock"
        )

    vendor_rows = []
    for package in new_external:
        prefix = f"vendor/{package['name']}-{package['version']}/"
        checks = json.loads(vendor_manifests[prefix + ".cargo-checksum.json"])
        # A git dependency is not a registry archive: cargo writes a null
        # `package` and the lock carries no checksum, so the comparison is
        # null-to-absent and still meaningful.
        if checks.get("package") != package.get("checksum"):
            raise RefreshError(
                f"vendor checksum manifest for {package['name']} {package['version']} "
                "does not match the lock"
            )
        manifest = tomllib.loads(
            vendor_manifests[prefix + "Cargo.toml"].decode()
        )
        if (
            manifest["package"]["name"] != package["name"]
            or manifest["package"]["version"] != package["version"]
        ):
            raise RefreshError(
                f"vendored manifest identity mismatch for {package['name']} {package['version']}"
            )
        for name, digest in checks["files"].items():
            actual = observed.get(prefix + name)
            if actual is None or actual["sha256"] is None or actual["sha256"] != digest:
                raise RefreshError(
                    f"vendored file '{name}' for {package['name']} {package['version']} "
                    "failed its checksum"
                )
        vendor_rows.append(
            {
                "name": package["name"],
                "version": package["version"],
                "source": package["source"],
                "verified_files": len(checks["files"]),
            }
        )

    new_index = copy.deepcopy(old)
    advance_git_index_rows(new_index, moved_git)
    for row, digest, _ in tree_moves:
        for index_row in new_index["path_dependencies"]:
            if index_row["identity"] == row["identity"]:
                index_row["patched_tree_sha256"] = digest
        trees = new_index.get("path_dependency_trees", {})
        if trees.get(row["identity"]) != row["patched_tree_sha256"]:
            raise RefreshError(
                f"path_dependency_trees does not bind {row['identity']} to its row's tree"
            )
        trees[row["identity"]] = digest
    for row, _ in added_path_rows:
        new_index["path_dependencies"] = sorted(
            [*new_index.get("path_dependencies", []), row], key=lambda row: row["identity"]
        )
        new_index.setdefault("path_dependency_trees", {})[row["identity"]] = row["patched_tree_sha256"]
    if upgraded_rows:
        replaced = set(upgrade_forward)
        new_index["packages"] = sorted(
            [row for row in new_index["packages"] if normalize_identity(row["identity"]) not in replaced]
            + upgraded_rows, key=lambda row: row["name"].lower(),
        )
    if removed_external:
        new_index["packages"] = [
            p for p in new_index["packages"] if p["identity"] not in removed_identities
        ]
        new_index["population"]["source_package_count"] = len(new_external)
    if added_rows:
        new_index["packages"] = sorted(
            new_index["packages"] + added_rows,
            key=lambda row: row["name"].lower(),
        )
        new_index["population"]["source_package_count"] = len(new_external)
    if promoted_rows:
        by_identity = {row["identity"]: row for row in promoted_rows}
        new_index["packages"] = [by_identity.get(row["identity"], row) for row in new_index["packages"]]
    for row in new_index["packages"]:
        if normalize_identity(row["identity"]) in departed:
            row["windows_notice_population"] = False
    if gained or lost or departed:
        count = (
            old["population"]["windows_notice_package_count"]
            + len(gained) - len(lost) - len(departed)
        )
        if count != len(selected):
            raise RefreshError(
                f"the committed windows_notice_package_count plus {len(gained)} "
                f"admitted and minus {len(lost)} removed and {len(departed)} departed "
                f"package(s) is {count}, not the {len(selected)} the current lock selects"
            )
        new_index["population"]["windows_notice_package_count"] = count
    new_notices = None
    if set(added_texts) & text_removals:
        raise RefreshError("a notice text cannot be both removed and added")
    if set(added_texts) - set(committed_texts) or text_removals:
        # The file is rewritten whole, so first prove the layout this script
        # renders is the one the committed file already has. Otherwise the
        # rewrite would silently reformat every existing text.
        rendered, rendered_index = render_notices(committed_texts)
        if rendered != notices or rendered_index != sorted(
            old["notice_texts"], key=lambda row: row["byte_start_inclusive"]
        ):
            raise RefreshError(
                "rendering the committed notice texts does not reproduce "
                f"{NOTICES_RELATIVE_PATH} byte for byte; refusing to rewrite it"
            )
        new_notices, new_index["notice_texts"] = render_notices(
            {key: text for key, text in committed_texts.items() if key not in text_removals}
            | added_texts
        )
        new_index["notices_sha256"] = sha256_bytes(new_notices)
    new_index["cargo_lock_sha256"] = lock_hash
    new_index["population"]["query"] = (
        "cargo metadata --manifest-path core/Cargo.toml --locked --offline --format-version 1 "
        f"--filter-platform {FILTER_PLATFORM} {' '.join(shipped_feature_arguments(repo))}; "
        "inventory roots; follow non-dev dependency edges"
    )
    new_index["population"]["shipped_feature_arguments"] = shipped_feature_arguments(repo)
    new_index["population"]["query_utc"] = datetime.datetime.now(
        datetime.timezone.utc
    ).isoformat()
    new_index["population"]["source_sha256"] = external_population_sha256(new_external)
    new_index["dependency_source_companion"] = {
        "filename": new_archive_path.name,
        "bytes": new_archive_path.stat().st_size,
        "sha256": sha256_file(new_archive_path),
    }

    encoded = (json.dumps(new_index, indent=2, sort_keys=True) + "\n").encode()
    for fragment in FORBIDDEN_PATH_FRAGMENTS:
        if fragment.encode() in encoded:
            raise RefreshError(
                f"the regenerated index contains an operator-internal path fragment: {fragment!r}"
            )
    id_match = FORBIDDEN_ID_PATTERN.search(encoded)
    if id_match:
        raise RefreshError(
            "the regenerated index contains what looks like an internal work-item id: "
            f"{id_match.group().decode(errors='replace')!r}"
        )

    report = {
        "workspace_version_or_existing_dependency_edge_changes": workspace_delta,
        "revendored_git_packages": revendored,
        "reviewed_removed_notice_sources": [
            f"{name}@{version}:{member}" for name, version, member in sorted(notice_source_removals)
        ],
        "licence_identical_registry_upgrades": [
            {"from": added_identity(left), "to": added_identity(right),
             "archive_sha256": right["checksum"]} for left, right in upgrades
            if not any((name, version) == (right["name"], right["version"])
                       for name, version, _ in notice_source_removals)
        ],
        "added_packages_outside_windows_notice_closure": [
            {
                "identity": row["identity"],
                "license_expression": row["license_expression"],
                "notice_references": len(row["notice_references"]),
            }
            for row in added_rows
            if not row["windows_notice_population"]
        ],
        "added_packages_inside_windows_notice_closure": [
            {
                "identity": row["identity"],
                "license_expression": row["license_expression"],
                "notice_references": [
                    {
                        "kind": reference["source"]["kind"],
                        "member": reference["source"].get("member"),
                        "sha256": reference["sha256"],
                    }
                    for reference in row["notice_references"]
                ],
            }
            for row in added_rows
            if row["windows_notice_population"]
        ],
        "licence_elections": [
            {
                "identity": row["identity"],
                "license_expression": row["license_expression"],
                "elected": elected_permissive_alternative(row["license_expression"]),
            }
            for row in added_rows + promoted_rows
            if (row["windows_notice_population"]
                or (row["name"], row["version"]) in licence_elections)
            and not licence_ids(row["license_expression"]) <= PERMISSIVE_LICENSE_IDS
        ],
        "promoted_existing_packages": [row["identity"] for row in promoted_rows],
        "removed_packages": [
            {
                "identity": f"{row['name']}@{row['version']} ({row['source']})",
                "left_windows_notice_closure": added_identity(row) in lost,
            }
            for row in removed_external
        ],
        "departed_packages_left_in_lock": sorted(departed),
        "removed_vendor_members": len(expected_dropped - tree_removed),
        "path_dependency_tree_moves": tree_report,
        "added_path_dependencies": [
            {"identity": row["identity"], "license_expression": row["license_expression"],
             "tree_sha256": row["patched_tree_sha256"], "notice_references": len(row["notice_references"])}
            for row, _ in added_path_rows
        ],
        "added_notice_texts": sorted(set(added_texts) - set(committed_texts)),
        "removed_notice_texts": sorted(text_removals),
        "windows_notice_package_count": len(selected),
        "external_package_count": len(new_external),
        "external_population_sha256": new_index["population"]["source_sha256"],
        "selected_external_identities": sorted(selected),
        "new_archive": new_index["dependency_source_companion"],
        "vendor_verification": vendor_rows,
    }
    (out_dir / "refresh-report.json").write_text(
        json.dumps(report, indent=2, sort_keys=True) + "\n"
    )

    return {
        "new_index": new_index,
        "new_index_encoded": encoded,
        "new_notices": new_notices,
        "report": report,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "--repo",
        type=Path,
        default=ROOT,
        help="solstone-journal checkout root (default: this script's own checkout)",
    )
    parser.add_argument(
        "--check-closure",
        action="store_true",
        help=(
            "write nothing: refuse if the Windows notice closure reaches a package "
            "the committed index doesn't mark as noticed"
        ),
    )
    parser.add_argument(
        "--prior-archive",
        type=Path,
        help="path to the currently-committed dependency_source_companion .tar.gz",
    )
    parser.add_argument(
        "--prior-metadata",
        type=Path,
        default=None,
        help=(
            "'cargo metadata' JSON captured when --prior-archive was produced; "
            f"only needed when that archive's embedded '{GRAPH_MEMBER_NAME}' member is "
            "missing or not in the shape this script writes"
        ),
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=None,
        help="output directory for the new archive and report (default: a fresh temp dir)",
    )
    parser.add_argument(
        "--vendor-dir",
        type=Path,
        default=None,
        help=(
            "an already-produced `cargo vendor --locked --versioned-dirs` tree for "
            "the current lock, reused instead of running the acquisition again; "
            "only consulted when a git pin moved or a package was added"
        ),
    )
    parser.add_argument(
        "--admit-closure-addition",
        action="append",
        default=[],
        metavar="NAME@VERSION",
        help=(
            "a registry package this lock adds inside the Windows notice closure, "
            "whose licence has been reviewed; repeat once per package. Any "
            "in-closure addition not named here refuses."
        ),
    )
    parser.add_argument(
        "--admit-licence-election",
        action="append",
        default=[],
        metavar="NAME@VERSION",
        help=(
            "a registry package this lock adds outside the Windows notice closure "
            "whose licence is a flat disjunction with one wholly permissive "
            "alternative, reviewed; that alternative is elected and reported. "
            "Repeat once per package."
        ),
    )
    parser.add_argument(
        "--admit-closure-promotion", action="append", default=[], metavar="NAME@VERSION",
        help=(
            "reviewed unchanged registry package entering the shipped-feature notice closure; "
            "a flat disjunction with one wholly permissive alternative is elected and reported"
        ),
    )
    parser.add_argument(
        "--admit-standard-apache-text", action="append", default=[], metavar="NAME@VERSION",
        help="reviewed promotion or in-closure addition publishing an Apache-2.0 option but no text; "
        "acquire the canonical licence",
    )
    parser.add_argument(
        "--admit-canonical-licence-text", action="append", default=[], metavar="NAME@VERSION",
        help=(
            "reviewed promotion declaring one permissive licence and publishing no text "
            "in its archive or upstream; use the held canonical text of that licence"
        ),
    )
    parser.add_argument(
        "--canonical-copyright", action="append", default=[], nargs=3,
        metavar=("NAME@VERSION", "SOURCE", "LINE"),
        help=(
            "the copyright LINE the authors state for a crate named in "
            "--admit-canonical-licence-text, and the SOURCE it was read from; "
            "each admission needs this or --canonical-copyright-none"
        ),
    )
    parser.add_argument(
        "--canonical-copyright-none", action="append", default=[], metavar="NAME@VERSION",
        help=(
            "the authors of a crate named in --admit-canonical-licence-text state no "
            "copyright line; use 'Copyright (c) the <name> authors (<repository>)'"
        ),
    )
    parser.add_argument(
        "--admit-closure-removal", action="append", default=[], metavar="NAME@VERSION",
        help=(
            "a registry package this lock removes from inside the Windows notice "
            "closure, reviewed as no longer needed by anything shipped; repeat once "
            "per package. Any in-closure removal not named here refuses."
        ),
    )
    parser.add_argument(
        "--admit-notice-text-removal", action="append", default=[], metavar="SHA256",
        help=(
            "a NOTICES text that a named registry removal leaves referenced by no "
            "surviving package, reviewed as no longer needed; repeat once per text. "
            "Any orphaned text not named here refuses."
        ),
    )
    parser.add_argument(
        "--admit-closure-departure", action="append", default=[], metavar="NAME@VERSION",
        help=(
            "an unchanged registry package this lock keeps that a named removal "
            "takes out of the Windows notice closure, reviewed as no longer shipped; "
            "it stays indexed outside the notice population. Repeat once per package."
        ),
    )
    parser.add_argument(
        "--admit-removed-notice-source", action="append", default=[], metavar="NAME@VERSION:MEMBER",
        help="reviewed indexed source removed by a registry upgrade; name the new version and each absent member",
    )
    parser.add_argument(
        "--admit-path-dependency-tree", action="append", default=[], metavar="NAME@VERSION",
        help=(
            "a vendored path dependency (core/vendor/<name>) whose tree changed and was reviewed; "
            "its archive tree becomes the checkout's and its tree digest moves. Licence members may not change."
        ),
    )
    parser.add_argument(
        "--admit-path-dependency-addition", action="append", default=[], metavar="NAME@VERSION",
        help=(
            "a vendored path dependency (core/vendor/<name>) that Windows newly reaches and whose licence "
            "was reviewed; its row, licence texts and tree are added"
        ),
    )
    args = parser.parse_args(argv)

    repo = args.repo.resolve()
    if args.check_closure:
        try:
            return check_notice_closure(repo)
        except RefreshError as error:
            print(f"closure check refused: {error}", file=sys.stderr)
            return 1
    if args.prior_archive is None:
        parser.error("--prior-archive is required unless --check-closure is given")
    out_dir = (
        args.out.resolve()
        if args.out
        else Path(tempfile.mkdtemp(prefix="windows-rust-notice-refresh-"))
    )
    prior_metadata = args.prior_metadata.resolve() if args.prior_metadata else None

    try:
        result = refresh(
            repo,
            args.prior_archive.resolve(),
            prior_metadata,
            out_dir,
            args.vendor_dir.resolve() if args.vendor_dir else None,
            parse_admissions(args.admit_closure_addition),
            parse_admissions(args.admit_closure_promotion),
            parse_admissions(args.admit_standard_apache_text),
            parse_admissions(args.admit_closure_removal),
            parse_text_removals(args.admit_notice_text_removal),
            parse_notice_source_removals(args.admit_removed_notice_source),
            parse_admissions(args.admit_closure_departure),
            parse_admissions(args.admit_path_dependency_tree),
            parse_admissions(args.admit_path_dependency_addition),
            parse_admissions(args.admit_licence_election),
            parse_canonical_admissions(
                args.admit_canonical_licence_text, args.canonical_copyright,
                args.canonical_copyright_none,
            ),
        )
    except RefreshError as error:
        print(f"refresh refused: {error}", file=sys.stderr)
        return 1

    index_path = repo / INDEX_RELATIVE_PATH
    index_path.write_bytes(result["new_index_encoded"])
    if result["new_notices"] is not None:
        (repo / NOTICES_RELATIVE_PATH).write_bytes(result["new_notices"])

    print(
        json.dumps(
            {
                "index_written": str(index_path),
                "notices_written": result["new_notices"] is not None,
                "new_archive_path": str(
                    out_dir
                    / result["new_index"]["dependency_source_companion"]["filename"]
                ),
                **result["report"],
            },
            indent=2,
            sort_keys=True,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

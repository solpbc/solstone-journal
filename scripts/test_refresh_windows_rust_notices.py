#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Dependency-edge admission regressions for the mechanical notice refresh."""
import contextlib
import copy
import io
import json
import sys
import tarfile
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from unittest.mock import patch
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import refresh_windows_rust_notices as refresh

SOURCE = "registry+https://github.com/rust-lang/crates.io-index"


def package(name, version="1.0.0", source=None, dependencies=None):
    row = {"name": name, "version": version}
    if source:
        row.update(source=source, checksum="unchanged")
    if dependencies:
        row["dependencies"] = dependencies
    return row


def graph(extra_edge=False, digest_reachable=True):
    edge = lambda key: {"pkg": key, "dep_kinds": [{"kind": None}]}
    return {
        "workspace:app": {"deps": [edge("workspace:indexer")] + (
            [edge("digest")] if digest_reachable else []
        )},
        "workspace:indexer": {"deps": [edge("digest")] if extra_edge else []},
        "digest": {"deps": []},
    }


class StandaloneInventoryRoots(unittest.TestCase):
    def test_windows_roots_separate_ocr_without_hiding_unaccounted_binaries(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            inventory = root / refresh.INVENTORY_RELATIVE_PATH
            inventory.parent.mkdir(parents=True)
            inventory.write_text(
                '[[entry]]\nkind="bin"\npackage="app"\ntargets=["windows-x86_64"]\n'
                '[[entry]]\nkind="bin"\npackage="solstone-screen-ocr-helper"\ntargets=["windows-x86_64"]\n'
                '[[entry]]\nkind="bin"\npackage="unaccounted"\ntargets=["windows-x86_64"]\n'
            )
            roots = refresh.windows_roots(root)
            self.assertEqual(roots, ["app", "unaccounted"])
            metadata = {"packages": [{"id": "app", "name": "app", "source": None}],
                        "resolve": {"nodes": [{"id": "app", "deps": []}]}}
            with self.assertRaisesRegex(refresh.RefreshError, "expected one workspace package"):
                refresh.selected_external_identities(metadata, roots)


class ExistingDependencyEdges(unittest.TestCase):
    def setUp(self):
        self.old = {"package": [
            package("app", dependencies=["indexer", "digest"]),
            package("indexer"),
            package("digest", source=SOURCE),
        ]}
        self.new = copy.deepcopy(self.old)
        self.new["package"][1]["dependencies"] = ["digest"]

    def admit(self, old_graph=None, new_graph=None):
        before = [p for p in self.old["package"] if p.get("source")]
        after = [p for p in self.new["package"] if p.get("source")]
        self.assertEqual(refresh.classify_external_delta(before, after), ([], []))
        changes = refresh.workspace_version_or_existing_dependency_edge_delta(
            self.old, self.new, external_unchanged=before == after
        )
        refresh.require_explained_notice_closure(
            old_graph or graph(), new_graph or graph(extra_edge=True), ["app"]
        )
        return changes

    def test_existing_external_edge_preserves_notice_closure(self):
        self.assertEqual(self.admit(), ["indexer"])

    def test_removed_existing_edge_preserves_notice_closure(self):
        self.old, self.new = self.new, self.old
        self.assertEqual(self.admit(), ["indexer"])

    def test_newly_reachable_external_package_refuses(self):
        with self.assertRaisesRegex(refresh.RefreshError, "notice closure changed"):
            self.admit(graph(digest_reachable=False), graph(extra_edge=True))

    def test_changed_external_population_refuses(self):
        # A removal (or an upgrade, which reads as one) always refuses; an
        # addition is a candidate the closure and licence checks decide.
        self.old["package"].append(package("unknown", source=SOURCE))
        with self.assertRaisesRegex(refresh.RefreshError, "population changed"):
            self.admit()

    def test_changed_external_row_cannot_be_admitted_by_claiming_equality(self):
        self.new["package"][2]["checksum"] = "changed"
        with self.assertRaises(refresh.RefreshError):
            self.admit()
        with self.assertRaises(refresh.RefreshError):
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, self.new, external_unchanged=True
            )

    def test_unknown_dependency_refuses(self):
        self.new["package"][1]["dependencies"] = ["unknown"]
        with self.assertRaises(refresh.RefreshError):
            self.admit()

    def test_ambiguous_bare_name_refuses_but_exact_version_resolves(self):
        for lock in (self.old, self.new):
            lock["package"].append(package("digest", version="2.0.0", source=SOURCE))
        with self.assertRaises(refresh.RefreshError):
            self.admit()
        self.new["package"][1]["dependencies"] = ["digest 1.0.0"]
        self.assertEqual(self.admit(), ["indexer"])

    def test_source_qualification_is_exact(self):
        packages = [package("digest", source=SOURCE), package("digest", source="registry+https://other.example/index")]
        self.assertIsNone(refresh._resolve_lock_dependency("digest 1.0.0", packages))
        self.assertEqual(refresh._resolve_lock_dependency(f"digest 1.0.0 ({SOURCE})", packages), ("digest", "1.0.0", SOURCE))
        self.assertIsNone(refresh._resolve_lock_dependency("digest 1.0.0 (unknown)", packages))

    def test_second_version_qualifies_an_existing_workspace_edge(self):
        extra = package("digest", version="2.0.0", source=SOURCE)
        self.new["package"].append(extra)
        self.new["package"][0]["dependencies"] = ["indexer", "digest 1.0.0"]
        self.new["package"][1]["dependencies"] = ["digest 1.0.0"]
        self.assertEqual(
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, self.new, external_unchanged=False,
                added=frozenset({("digest", "2.0.0", SOURCE)}),
            ),
            ["app", "indexer"],
        )
        self.new["package"][1]["dependencies"] = ["digest"]
        with self.assertRaises(refresh.RefreshError):
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, self.new, external_unchanged=False,
                added=frozenset({("digest", "2.0.0", SOURCE)}),
            )

    def test_existing_workspace_edge_and_version_move_remain_supported(self):
        self.new["package"][1]["dependencies"] = ["app"]
        self.new["package"][0]["version"] = "2.0.0"
        self.assertEqual(self.admit(), ["app", "indexer"])

    def test_workspace_edge_survives_unrelated_external_git_pin(self):
        git_old = "git+https://example.invalid/spl?tag=v1#" + "a" * 40
        git_new = "git+https://example.invalid/spl?tag=v2#" + "b" * 40
        self.old["package"].append(package("spl-core", source=git_old))
        self.new["package"].append(package("spl-core", source=git_new))
        self.new["package"][1]["dependencies"] = ["app"]
        before = [p for p in self.old["package"] if p.get("source")]
        after = [p for p in self.new["package"] if p.get("source")]
        self.assertEqual(len(refresh.classify_external_delta(before, after)[0]), 1)
        self.assertEqual(
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, self.new, external_unchanged=before == after
            ),
            ["indexer"],
        )

    def test_existing_external_edge_survives_unrelated_external_git_pin(self):
        git_old = "git+https://example.invalid/spl?tag=v1#" + "a" * 40
        git_new = "git+https://example.invalid/spl?tag=v2#" + "b" * 40
        self.old["package"].append(package("spl-core", source=git_old))
        self.new["package"].append(package("spl-core", source=git_new))
        self.assertEqual(
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, self.new, external_unchanged=False
            ),
            ["indexer"],
        )


    def test_workspace_edge_to_the_moved_git_package_is_the_same_package(self):
        git_old = "git+https://example.invalid/spl?tag=v1#" + "a" * 40
        git_new = "git+https://example.invalid/spl?tag=v2#" + "b" * 40
        self.old["package"].append(package("spl-core", source=git_old))
        self.new["package"].append(package("spl-core", source=git_new))
        # app also gains an ordinary workspace edge, so its edges are compared
        # by identity (the shape solstone-core took at spl-rust v0.12.0).
        self.old["package"][0]["dependencies"] = ["digest", "spl-core"]
        self.new["package"][0]["dependencies"] = ["indexer", "digest", "spl-core"]
        self.new["package"][0]["version"] = "2.0.0"
        moved = {("spl-core", "1.0.0", git_old): ("spl-core", "1.0.0", git_new)}
        # Without the proven move the edge reads as one to a package that vanished.
        with self.assertRaisesRegex(refresh.RefreshError, "changed beyond"):
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, self.new, external_unchanged=False
            )
        self.assertEqual(
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, self.new, external_unchanged=False, moved_git=moved
            ),
            ["app", "indexer"],
        )
        # An existing crate that newly takes an edge to the moved package's new pin.
        gained = copy.deepcopy(self.new)
        gained["package"][1]["dependencies"] = ["digest", "spl-core"]
        self.assertEqual(
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, gained, external_unchanged=False, moved_git=moved
            ),
            ["app", "indexer"],
        )
        with self.assertRaisesRegex(refresh.RefreshError, "changed beyond"):
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, gained, external_unchanged=False
            )
        # The move maps only its own pair: an edge to some other git package still refuses.
        other = "git+https://example.invalid/other?tag=v1#" + "c" * 40
        self.new["package"].append(package("other", source=other))
        self.new["package"][0]["dependencies"] = ["indexer", "digest", "spl-core", "other"]
        with self.assertRaisesRegex(refresh.RefreshError, "changed beyond"):
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, self.new, external_unchanged=False, moved_git=moved
            )

    def test_added_workspace_crate_may_depend_on_the_moved_git_package(self):
        git_old = "git+https://example.invalid/spl?tag=v1#" + "a" * 40
        git_new = "git+https://example.invalid/spl?tag=v2#" + "b" * 40
        self.old["package"].append(package("spl-core", source=git_old))
        self.new["package"].append(package("spl-core", source=git_new))
        self.new["package"].append(package("linker", dependencies=["spl-core"]))
        moved = {("spl-core", "1.0.0", git_old): ("spl-core", "1.0.0", git_new)}
        declared = frozenset({"app", "indexer", "linker"})
        with self.assertRaisesRegex(refresh.RefreshError, "added workspace crate"):
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, self.new, external_unchanged=False, declared_workspace=declared
            )
        self.assertEqual(
            refresh.workspace_version_or_existing_dependency_edge_delta(
                self.old, self.new, external_unchanged=False,
                declared_workspace=declared, moved_git=moved,
            ),
            ["added:linker", "indexer"],
        )


class ExternalPopulationDigest(unittest.TestCase):
    def test_order_independent(self):
        a = [package("digest", source=SOURCE), package("indexer", version="2.0.0", source=SOURCE)]
        b = list(reversed(a))
        self.assertEqual(
            refresh.external_population_sha256(a), refresh.external_population_sha256(b)
        )

    def test_changed_population_changes_digest(self):
        a = [package("digest", source=SOURCE)]
        b = [package("digest", version="2.0.0", source=SOURCE)]
        self.assertNotEqual(
            refresh.external_population_sha256(a), refresh.external_population_sha256(b)
        )


class GitPinVendorDelta(unittest.TestCase):
    prefix = "vendor/spl-transport-0.1.0/"

    def test_unchanged_git_pin_survives_lock_dependency_disambiguation(self):
        source = "git+https://example.invalid/spl?tag=v1#" + "a" * 40
        before = [package("spl-core", source=source, dependencies=["nix"])]
        after = [package("spl-core", source=source, dependencies=["nix 0.30.1"])]
        self.assertEqual(refresh.classify_external_delta(before, after), ([], []))

    def test_git_pin_may_change_resolved_edges_before_closure_check(self):
        old_source = "git+https://example.invalid/spl?tag=v1#" + "a" * 40
        new_source = "git+https://example.invalid/spl?tag=v2#" + "b" * 40
        before = [package("spl-core", source=old_source, dependencies=["base64"])]
        after = [package("spl-core", source=new_source, dependencies=["base64", "indexmap"])]
        self.assertEqual(refresh.classify_external_delta(before, after), ([(before[0], after[0])], []))

    def test_git_pin_still_refuses_unrelated_row_change(self):
        old_source = "git+https://example.invalid/spl?tag=v1#" + "a" * 40
        new_source = "git+https://example.invalid/spl?tag=v2#" + "b" * 40
        before = [package("spl-core", source=old_source)]
        after = [package("spl-core", source=new_source)]
        after[0]["checksum"] = "changed"
        with self.assertRaisesRegex(refresh.RefreshError, "changed beyond"):
            refresh.classify_external_delta(before, after)

    def test_added_file_under_moved_prefix_is_admitted(self):
        prior = {self.prefix + "src/lib.rs"}
        fresh = {self.prefix + "src/lib.rs", self.prefix + "src/observe.rs"}
        self.assertEqual(
            refresh.admit_git_pin_vendor_delta(prior, fresh, (self.prefix,)),
            [self.prefix + "src/observe.rs"],
        )

    def test_identical_member_set_returns_empty(self):
        members = {self.prefix + "src/lib.rs"}
        self.assertEqual(
            refresh.admit_git_pin_vendor_delta(members, members, (self.prefix,)),
            [],
        )

    def test_added_file_outside_moved_prefix_refuses(self):
        prior = {self.prefix + "src/lib.rs"}
        fresh = {self.prefix + "src/lib.rs", "vendor/other-1.0.0/src/lib.rs"}
        with self.assertRaisesRegex(refresh.RefreshError, "moved package prefix"):
            refresh.admit_git_pin_vendor_delta(prior, fresh, (self.prefix,))

    def test_removed_file_refuses(self):
        prior = {self.prefix + "src/lib.rs", self.prefix + "src/old.rs"}
        fresh = {self.prefix + "src/lib.rs"}
        with self.assertRaisesRegex(refresh.RefreshError, "moved package prefix"):
            refresh.admit_git_pin_vendor_delta(prior, fresh, (self.prefix,))

    def substitutions(self, fresh_digest_manifest, removed_prefixes, prior_ignore=False,
                      git_files=(".gitignore",), vouched=True, registry=True):
        """Run build_git_substitutions over a tiny prior archive and vendor tree.

        The prior archive carries the moved git package, a removed registry
        package and a surviving registry package whose checksum manifest was
        written in the licence-identical upgrade's sorted-key form. With
        `prior_ignore`, it also carries `git_files`, which cargo vendor omits,
        listed in that manifest only when `vouched`. Without `registry`, the
        vouching manifest is a git package's (`"package": null`).
        """
        moved = "vendor/spl-core-0.1.0/"
        prior = {
            moved + "src/lib.rs": b"old\n",
            "vendor/p256-0.13.2/src/lib.rs": b"p256\n",
            "vendor/digest-1.0.0/src/lib.rs": b"digest\n",
            "vendor/digest-1.0.0/.cargo-checksum.json": json.dumps(
                {"files": {"src/lib.rs": "d" * 64}, "package": "c" * 64}, sort_keys=True
            ).encode(),
        }
        fresh = dict(prior)
        if prior_ignore:
            manifest = "vendor/digest-1.0.0/.cargo-checksum.json"
            checksum = json.loads(prior[manifest])
            for git_file in git_files:
                ignored = b"/target\n" if git_file == ".gitignore" else b"*.bin binary\n"
                if vouched:
                    checksum["files"][git_file] = refresh.sha256_bytes(ignored)
                prior["vendor/digest-1.0.0/" + git_file] = ignored
            if not registry:
                checksum["package"] = None
            prior[manifest] = json.dumps(checksum).encode()
        del fresh["vendor/p256-0.13.2/src/lib.rs"]
        fresh[moved + "src/lib.rs"] = b"new\n"
        fresh["vendor/digest-1.0.0/.cargo-checksum.json"] = fresh_digest_manifest
        old_source = "git+https://example.invalid/spl?tag=v1#" + "a" * 40
        new_source = "git+https://example.invalid/spl?tag=v2#" + "b" * 40
        moved_git = [(package("spl-core", "0.1.0", old_source), package("spl-core", "0.1.0", new_source))]
        with tempfile.TemporaryDirectory() as scratch:
            archive = Path(scratch) / "prior.tar.gz"
            with tarfile.open(archive, "w:gz") as tar:
                for name, data in prior.items():
                    info = tarfile.TarInfo(name)
                    info.size = len(data)
                    tar.addfile(info, io.BytesIO(data))
            vendor = Path(scratch) / "vendor"
            for name, data in fresh.items():
                path = vendor / name.removeprefix("vendor/")
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)
            with patch.object(refresh, "verify_vendored_against_checkout"), patch.object(
                refresh, "git_source_substitutions", return_value={}
            ):
                return refresh.build_git_substitutions(
                    Path(scratch), archive, moved_git, {}, vendor, [], removed_prefixes
                )

    def compact(self, files_digest):
        return json.dumps(
            {"$comment": "cargo vendor", "files": {"src/lib.rs": files_digest}, "package": "c" * 64},
            separators=(",", ":"),
        ).encode()

    def test_removed_registry_prefix_is_excluded_and_reformatted_manifest_keeps_prior_bytes(self):
        removed = ("vendor/p256-0.13.2/",)
        self.assertEqual(
            self.substitutions(self.compact("d" * 64), removed),
            {"vendor/spl-core-0.1.0/src/lib.rs": b"new\n"},
        )
        # Without the removal named, the vanished member refuses as before.
        with self.assertRaisesRegex(refresh.RefreshError, "moved package prefix"):
            self.substitutions(self.compact("d" * 64), ())
        # A manifest that attests different bytes is a change outside the move.
        with self.assertRaisesRegex(refresh.RefreshError, "outside the packages whose pin moved"):
            self.substitutions(self.compact("e" * 64), removed)
        with self.assertRaisesRegex(refresh.RefreshError, "no files map"):
            self.substitutions(b'{"package": null}', removed)

    def test_registry_gitignore_omitted_by_vendor_stays_in_the_prior_archive(self):
        removed = ("vendor/p256-0.13.2/",)
        self.assertEqual(
            self.substitutions(self.compact("d" * 64), removed, prior_ignore=True),
            {"vendor/spl-core-0.1.0/src/lib.rs": b"new\n"},
        )
        with self.assertRaisesRegex(refresh.RefreshError, "outside the packages whose pin moved"):
            self.substitutions(self.compact("e" * 64), removed, prior_ignore=True)

    def test_registry_gitattributes_omitted_by_vendor_stays_in_the_prior_archive(self):
        # zip 9.0.5, acquired from its .crate by a licence-identical upgrade,
        # carries .gitattributes beside .gitignore; cargo vendor omits both.
        removed = ("vendor/p256-0.13.2/",)
        both = (".gitattributes", ".gitignore")
        self.assertEqual(
            self.substitutions(self.compact("d" * 64), removed, prior_ignore=True, git_files=both),
            {"vendor/spl-core-0.1.0/src/lib.rs": b"new\n"},
        )
        with self.assertRaisesRegex(refresh.RefreshError, "outside the packages whose pin moved"):
            self.substitutions(self.compact("e" * 64), removed, prior_ignore=True, git_files=both)
        # Carried only when the prior checksum manifest vouches for it.
        with self.assertRaisesRegex(refresh.RefreshError, "moved package prefix"):
            self.substitutions(self.compact("d" * 64), removed, prior_ignore=True,
                               git_files=(".gitattributes",), vouched=False)
        # And only for a registry package: a manifest with "package": null (a
        # git package whose pin did not move) does not carry it.
        with self.subTest(registry=False), self.assertRaisesRegex(refresh.RefreshError, "moved package prefix"):
            self.substitutions(self.compact("d" * 64), removed, prior_ignore=True,
                               git_files=(".gitattributes",), registry=False)


class SourceOfferArchive(unittest.TestCase):
    def test_checkout_git_metadata_is_not_archived(self):
        import io
        import pathlib
        import tarfile
        import tempfile

        with tempfile.TemporaryDirectory() as root:
            checkout = pathlib.Path(root)
            (checkout / ".git" / "logs").mkdir(parents=True)
            (checkout / ".git" / "config").write_text("[remote]\n")
            (checkout / ".git" / "logs" / "HEAD").write_text("identity\n")
            (checkout / ".cargo-ok").write_text("")
            (checkout / "src").mkdir()
            (checkout / "src" / "lib.rs").write_text("")
            (checkout / "LICENSE").write_text("licence\n")

            data = refresh.source_tar(checkout)

        with tarfile.open(fileobj=io.BytesIO(data)) as tar:
            names = sorted(tar.getnames())
        self.assertEqual(names, ["LICENSE", "src", "src/lib.rs"])


class RegistryAdditionOutsideClosure(unittest.TestCase):
    def added(self, name="resolver", source=SOURCE, checksum="c" * 64):
        row = package(name, source=source)
        row["checksum"] = checksum
        return row

    def test_registry_addition_is_returned_for_the_caller_to_check(self):
        before = [package("digest", source=SOURCE)]
        extra = self.added()
        moved, added = refresh.classify_external_delta(before, before + [extra])
        self.assertEqual((moved, added), ([], [extra]))

    def test_removal_still_refuses(self):
        before = [package("digest", source=SOURCE), package("old", source=SOURCE)]
        with self.assertRaisesRegex(refresh.RefreshError, "removed or upgraded"):
            refresh.classify_external_delta(before, [before[0], self.added()])

    def test_zip_upgrade_and_velopack_source_loss_still_refuses(self):
        before = [
            package("zip", version="2.4.2", source=SOURCE),
            package("zip", version="8.6.0", source=SOURCE),
            package("velopack", version="1.2.0", source=SOURCE),
        ]
        after = [package("zip", version="9.0.3", source=SOURCE)]
        with self.assertRaisesRegex(refresh.RefreshError, "removed or upgraded"):
            refresh.classify_external_delta(before, after)

    def test_git_addition_refuses(self):
        before = [package("digest", source=SOURCE)]
        git = "git+https://example.invalid/x?tag=v1#" + "a" * 40
        with self.assertRaisesRegex(refresh.RefreshError, "checksummed registry"):
            refresh.classify_external_delta(before, before + [self.added(source=git)])

    def test_workspace_edge_to_an_addition_is_admitted(self):
        extra = self.added()
        old = {"package": [package("app", dependencies=["digest"]), package("digest", source=SOURCE)]}
        new = copy.deepcopy(old)
        new["package"][0]["dependencies"] = ["digest", "resolver"]
        new["package"].append(extra)
        ids = frozenset({(extra["name"], extra["version"], extra["source"])})
        self.assertEqual(
            refresh.workspace_version_or_existing_dependency_edge_delta(
                old, new, external_unchanged=True, added=ids
            ),
            ["app"],
        )
        with self.assertRaisesRegex(refresh.RefreshError, "changed beyond"):
            refresh.workspace_version_or_existing_dependency_edge_delta(
                old, new, external_unchanged=True
            )

    def meta(self, license):
        return {"packages": [{"name": "resolver", "version": "1.0.0", "source": SOURCE, "license": license}]}

    def test_permissive_licences_are_admitted(self):
        for license in ("MIT OR Apache-2.0", "MIT/Apache-2.0", "(MIT OR Apache-2.0) AND Unicode-3.0", "MIT OR Apache-2.0 OR BSD-1-Clause"):
            refresh.require_permissive_additions(self.meta(license), [self.added()])

    def test_bzip2s_own_licence_is_admitted(self):
        refresh.require_permissive_additions(self.meta("bzip2-1.0.6"), [self.added()])
        # Only that one: an identifier is never matched by how it starts.
        for license in ("bzip2-1.0.5", "bzip2", "bzip2-1.0.6 AND GPL-2.0-only"):
            with self.assertRaisesRegex(refresh.RefreshError, "permissive"):
                refresh.require_permissive_additions(self.meta(license), [self.added()])

    def test_copyleft_or_missing_licence_refuses(self):
        for license in ("GPL-3.0-only", "MIT OR LGPL-2.1",
                        "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT", "", None):
            with self.assertRaisesRegex(refresh.RefreshError, "permissive"):
                refresh.require_permissive_additions(self.meta(license), [self.added()])

    blake3 = "CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception"

    def test_named_licence_election_admits_a_disjunction_beside_an_llvm_exception(self):
        named = frozenset({("resolver", "1.0.0")})
        for license, elected in (
            (self.blake3, "CC0-1.0"),
            ("Apache-2.0 WITH LLVM-exception OR MIT", "MIT"),
            ("Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT", "Apache-2.0"),
        ):
            found = refresh.require_permissive_additions(
                self.meta(license), [self.added()], elect_permissive=named
            )
            self.assertIn(("resolver", "1.0.0"), found)
            self.assertEqual(refresh.elected_permissive_alternative(license), elected)

    def test_llvm_exception_alternative_is_never_itself_elected(self):
        named = frozenset({("resolver", "1.0.0")})
        for license in (
            "Apache-2.0 WITH LLVM-exception OR GPL-2.0-only",
            "Apache-2.0 WITH LLVM-exception",
            "Apache-2.0 WITH LLVM-exception OR MIT WITH LLVM-exception",
            "Apache-2.0 with LLVM-exception OR MIT",
            "Apache-2.0 WITH Classpath-exception-2.0 OR GPL-2.0-only",
            "WITH WITH LLVM-exception OR MIT",
            "Apache-2.0 WITH LLVM-exception AND MIT OR GPL-2.0-only",
        ):
            self.assertIsNone(refresh.elected_permissive_alternative(license), license)
            with self.assertRaisesRegex(refresh.RefreshError, "permissive"):
                refresh.require_permissive_additions(
                    self.meta(license), [self.added()], elect_permissive=named
                )
        with self.assertRaisesRegex(refresh.RefreshError, "permissive"):
            refresh.require_permissive_additions(self.meta(self.blake3), [self.added()])


class RegistryEdgeReResolution(unittest.TestCase):
    def test_registry_row_with_only_new_edges_is_admitted(self):
        before = [package("curve", source=SOURCE), package("kdf", source=SOURCE)]
        after = copy.deepcopy(before)
        after[0]["dependencies"] = ["kdf"]
        self.assertEqual(refresh.classify_external_delta(before, after), ([], []))

    def test_registry_row_with_a_new_checksum_still_refuses(self):
        before = [package("curve", source=SOURCE)]
        after = copy.deepcopy(before)
        after[0]["dependencies"] = ["kdf"]
        after[0]["checksum"] = "changed"
        with self.assertRaisesRegex(refresh.RefreshError, "not a git dependency"):
            refresh.classify_external_delta(before, after)


class WorkspaceCrateRemoval(unittest.TestCase):
    def test_removed_workspace_crate_and_its_dropped_edges_are_admitted(self):
        old = {"package": [package("app", dependencies=["transfer"]), package("transfer")]}
        new = {"package": [package("app")]}
        self.assertEqual(
            refresh.workspace_version_or_existing_dependency_edge_delta(
                old, new, external_unchanged=True
            ),
            ["removed:transfer", "app"],
        )

    def test_added_workspace_crate_still_refuses(self):
        old = {"package": [package("app")]}
        new = {"package": [package("app"), package("fresh")]}
        with self.assertRaisesRegex(refresh.RefreshError, "crate was added"):
            refresh.workspace_version_or_existing_dependency_edge_delta(
                old, new, external_unchanged=True
            )


class RegistryAdditionInsideClosure(unittest.TestCase):
    """A package a Windows binary reaches is admitted only by name."""

    webview = f"webview@1.0.0 ({SOURCE})"
    digest = f"digest@1.0.0 ({SOURCE})"

    def graphs(self):
        edge = lambda key: {"pkg": key, "dep_kinds": [{"kind": None}]}
        old = {
            "workspace:app": {"deps": [edge(self.digest)]},
            self.digest: {"deps": []},
        }
        new = copy.deepcopy(old)
        new["workspace:shell"] = {"deps": [edge(self.digest), edge(self.webview)]}
        new[self.webview] = {"deps": []}
        return old, new

    def check(self, admitted=frozenset({webview}), added_workspace=frozenset({"shell"})):
        old, new = self.graphs()
        return refresh.require_explained_notice_closure(
            old,
            new,
            ["app", "shell"],
            added=frozenset({self.webview}),
            admitted=admitted,
            added_workspace=added_workspace,
        )

    def meta(self, license):
        return {"packages": [{"name": "webview", "version": "1.0.0", "source": SOURCE, "license": license}]}

    def lock_row(self):
        row = package("webview", source=SOURCE)
        row["checksum"] = "c" * 64
        return row

    def test_named_in_closure_addition_is_admitted(self):
        self.assertEqual(self.check(), {self.webview})
        refresh.require_permissive_additions(self.meta("MIT"), [self.lock_row()])

    def test_unnamed_in_closure_addition_refuses(self):
        with self.assertRaisesRegex(refresh.RefreshError, "--admit-closure-addition"):
            self.check(admitted=frozenset())

    named = frozenset({("webview", "1.0.0")})

    def test_copyleft_in_closure_addition_refuses_even_when_named(self):
        self.assertEqual(self.check(), {self.webview})
        for license in ("GPL-3.0-only", "MIT AND LGPL-2.1-or-later", None):
            with self.assertRaisesRegex(refresh.RefreshError, "permissive"):
                refresh.require_permissive_additions(
                    self.meta(license), [self.lock_row()], elect_permissive=self.named
                )

    def test_named_flat_disjunction_elects_its_permissive_alternative(self):
        for license, elected in (
            ("Apache-2.0 OR GPL-2.0-only", "Apache-2.0"),
            ("GPL-3.0-only OR MIT AND Unicode-3.0", "MIT AND Unicode-3.0"),
            ("MIT/LGPL-2.1", "MIT"),
        ):
            found = refresh.require_permissive_additions(
                self.meta(license), [self.lock_row()], elect_permissive=self.named
            )
            self.assertIn(("webview", "1.0.0"), found)
            self.assertEqual(refresh.elected_permissive_alternative(license), elected)

    def test_unnamed_flat_disjunction_with_copyleft_still_refuses(self):
        with self.assertRaisesRegex(refresh.RefreshError, "permissive"):
            refresh.require_permissive_additions(
                self.meta("Apache-2.0 OR GPL-2.0-only"), [self.lock_row()]
            )
        other = frozenset({("other", "1.0.0")})
        with self.assertRaisesRegex(refresh.RefreshError, "permissive"):
            refresh.require_permissive_additions(
                self.meta("Apache-2.0 OR GPL-2.0-only"), [self.lock_row()], elect_permissive=other
            )

    def test_named_parenthesized_or_with_disjunction_refuses(self):
        for license in (
            "(Apache-2.0 OR GPL-2.0-only)",
            "(MIT OR GPL-2.0-only) AND Apache-2.0",
            "Apache-2.0 WITH LLVM-exception OR GPL-2.0-only",
            "GPL-2.0-only WITH Classpath-exception-2.0 OR MIT",
            "MIT AND GPL-2.0-only OR LGPL-2.1",
            "MIT AND OR GPL-2.0-only",
            "OR GPL-2.0-only",
            "GPL-2.0-only with Classpath-exception-2.0 OR MIT",
            "MIT OR GPL-2.0-only AND",
            "MIT OR GPL-2.0-only Classpath-exception-2.0",
            "MIT OR GPL-2.0-only and LGPL-2.1",
            "MIT or GPL-2.0-only",
            "MIT AND AND Apache-2.0 OR GPL-2.0-only",
        ):
            with self.assertRaisesRegex(refresh.RefreshError, "permissive"):
                refresh.require_permissive_additions(
                    self.meta(license), [self.lock_row()], elect_permissive=self.named
                )

    def test_named_in_closure_disjunction_beside_an_llvm_exception_elects_the_permissive_side(self):
        license = "MIT OR Apache-2.0 WITH LLVM-exception"
        found = refresh.require_permissive_additions(
            self.meta(license), [self.lock_row()], elect_permissive=self.named
        )
        self.assertIn(("webview", "1.0.0"), found)
        self.assertEqual(refresh.elected_permissive_alternative(license), "MIT")
        with self.assertRaisesRegex(refresh.RefreshError, "permissive"):
            refresh.require_permissive_additions(self.meta(license), [self.lock_row()])

    def test_named_package_outside_the_closure_refuses(self):
        old, new = self.graphs()
        new["workspace:shell"]["deps"] = new["workspace:shell"]["deps"][:1]
        with self.assertRaisesRegex(refresh.RefreshError, "do not reach"):
            refresh.require_explained_notice_closure(
                old,
                new,
                ["app", "shell"],
                added=frozenset({self.webview}),
                admitted=frozenset({self.webview}),
                added_workspace=frozenset({"shell"}),
            )

    def test_existing_package_entering_the_closure_still_refuses(self):
        old, new = self.graphs()
        other = f"other@1.0.0 ({SOURCE})"
        new[other] = {"deps": []}
        new["workspace:shell"]["deps"].append({"pkg": other, "dep_kinds": [{"kind": None}]})
        with self.assertRaisesRegex(refresh.RefreshError, "notice closure changed"):
            refresh.require_explained_notice_closure(
                old,
                new,
                ["app", "shell"],
                added=frozenset({self.webview}),
                admitted=frozenset({self.webview, other}),
                added_workspace=frozenset({"shell"}),
            )

    def test_new_root_must_be_an_added_workspace_crate(self):
        with self.assertRaisesRegex(refresh.RefreshError, "absent from the recovered graph"):
            self.check(added_workspace=frozenset())

    def test_admission_operand_must_name_a_version(self):
        self.assertEqual(
            refresh.parse_admissions(["webview@1.0.0"]), {("webview", "1.0.0")}
        )
        for value in ("webview", "webview@", "@1.0.0", "a@b@c"):
            with self.assertRaisesRegex(refresh.RefreshError, "NAME@VERSION"):
                refresh.parse_admissions([value])


class ShippedFeaturesAndPromotions(unittest.TestCase):
    def test_metadata_uses_canonical_shipped_features(self):
        from unittest.mock import patch
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            features = root / "core/distribution/shipped-core-features.txt"
            features.parent.mkdir(parents=True)
            features.write_text("# release features\njournal-mcp-endpoint\nother # enabled\n\n")
            completed = type("Result", (), {"returncode": 0, "stdout": b"{}"})()
            with patch.object(refresh.subprocess, "run", return_value=completed) as run:
                refresh.query_cargo_metadata(root)
            argv = run.call_args.args[0]
            self.assertEqual(argv[-4:], ["--features", "solstone-core/journal-mcp-endpoint", "--features", "solstone-core/other"])

    def test_existing_gain_requires_explicit_promotion_and_stale_review_refuses(self):
        identity = f"digest@1.0.0 ({SOURCE})"
        old = {"workspace:app": {"deps": []}, identity: {"deps": []}}
        new = copy.deepcopy(old)
        new["workspace:app"]["deps"] = [{"pkg": identity, "dep_kinds": [{"kind": None}]}]
        with self.assertRaises(refresh.RefreshError):
            refresh.require_explained_notice_closure(old, new, ["app"])
        self.assertEqual(refresh.require_explained_notice_closure(old, new, ["app"], promoted=frozenset({identity})), {identity})
        with self.assertRaisesRegex(refresh.RefreshError, "do not reach"):
            refresh.require_explained_notice_closure(old, old, ["app"], promoted=frozenset({identity}))

    def test_standard_apache_requires_published_option_and_preserves_default_refusal(self):
        import io
        import tarfile
        row = {"name": "digest", "version": "1.0.0", "source": SOURCE,
               "license_expression": "Apache-2.0 OR MIT", "notice_references": []}
        import json
        root = Path(refresh.__file__).resolve().parent.parent
        index = json.loads((root / refresh.INDEX_RELATIVE_PATH).read_text())
        span = next(item for item in index["notice_texts"] if item["sha256"] == "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30")
        text = (root / refresh.NOTICES_RELATIVE_PATH).read_bytes()[span["byte_start_inclusive"]:span["byte_end_exclusive"]]
        with tempfile.TemporaryDirectory() as scratch:
            archive = Path(scratch) / "source.tar.gz"
            def write(expression, notice=False):
                with tarfile.open(archive, "w:gz") as tar:
                    data = f'[package]\nname="digest"\nversion="1.0.0"\nlicense="{expression}"\n'.encode()
                    info = tarfile.TarInfo("vendor/digest-1.0.0/Cargo.toml")
                    info.size = len(data)
                    tar.addfile(info, io.BytesIO(data))
                    if notice:
                        info = tarfile.TarInfo("vendor/digest-1.0.0/NOTICE")
                        info.size = 11
                        tar.addfile(info, io.BytesIO(b"attribution"))
            write(row["license_expression"])
            with self.assertRaises(refresh.RefreshError):
                refresh.promote_notice_rows(archive, [row])
            promoted, texts = refresh.promote_notice_rows(archive, [row], frozenset({("digest", "1.0.0")}), fetch=lambda url: (200, text))
            self.assertEqual(texts, {refresh.sha256_bytes(text): text})
            self.assertEqual(promoted[0]["notice_references"][0]["source"]["license_identifier"], "Apache-2.0")
            with self.assertRaisesRegex(refresh.RefreshError, "could not be acquired"):
                refresh.promote_notice_rows(archive, [row], frozenset({("digest", "1.0.0")}), fetch=lambda url: (200, text + b"changed"))
            write(row["license_expression"], notice=True)
            with self.assertRaisesRegex(refresh.RefreshError, "absent text"):
                refresh.promote_notice_rows(archive, [row], frozenset({("digest", "1.0.0")}), fetch=lambda url: (200, text))
            row["license_expression"] = "MIT"
            write("MIT")
            with self.assertRaisesRegex(refresh.RefreshError, "licence option"):
                refresh.promote_notice_rows(archive, [row], frozenset({("digest", "1.0.0")}))

    def test_promotion_reproduces_acquired_text_and_refuses_changed_notice(self):
        import io
        import tarfile
        text = b"MIT licence text with original attribution\n"
        row = {"name": "digest", "version": "1.0.0", "source": SOURCE,
               "license_expression": "MIT", "windows_notice_population": False,
               "notice_references": [{"bytes": len(text), "sha256": refresh.sha256_bytes(text),
                                      "source": {"kind": "cargo-registry-archive", "member": "LICENSE"}}]}
        with tempfile.TemporaryDirectory() as scratch:
            archive = Path(scratch) / "source.tar.gz"
            with tarfile.open(archive, "w:gz") as tar:
                for member, data in {"Cargo.toml": b'[package]\nname="digest"\nversion="1.0.0"\nlicense="MIT"\n', "LICENSE": text}.items():
                    info = tarfile.TarInfo("vendor/digest-1.0.0/" + member)
                    info.size = len(data)
                    tar.addfile(info, io.BytesIO(data))
            rows, texts = refresh.promote_notice_rows(archive, [row])
            self.assertTrue(rows[0]["windows_notice_population"])
            self.assertEqual(texts, {refresh.sha256_bytes(text): text})
            self.assertFalse(row["windows_notice_population"])
            row["notice_references"][0]["sha256"] = "0" * 64
            with self.assertRaisesRegex(refresh.RefreshError, "source text"):
                refresh.promote_notice_rows(archive, [row])

    def test_named_promotion_elects_a_flat_disjunction_and_refuses_the_rest(self):
        import io
        import tarfile
        text = b"CC0 1.0 Universal\n"

        def attempt(expression):
            row = {"name": "hasher", "version": "1.0.0", "source": SOURCE,
                   "license_expression": expression, "windows_notice_population": False,
                   "notice_references": [{"bytes": len(text), "sha256": refresh.sha256_bytes(text),
                                          "source": {"kind": "cargo-registry-archive", "member": "LICENSE_CC0"}}]}
            with tempfile.TemporaryDirectory() as scratch:
                archive = Path(scratch) / "source.tar.gz"
                manifest = f'[package]\nname="hasher"\nversion="1.0.0"\nlicense="{expression}"\n'.encode()
                with tarfile.open(archive, "w:gz") as tar:
                    for member, data in {"Cargo.toml": manifest, "LICENSE_CC0": text}.items():
                        info = tarfile.TarInfo("vendor/hasher-1.0.0/" + member)
                        info.size = len(data)
                        tar.addfile(info, io.BytesIO(data))
                return refresh.promote_notice_rows(archive, [row])

        rows, texts = attempt("CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception")
        self.assertTrue(rows[0]["windows_notice_population"])
        self.assertEqual(texts, {refresh.sha256_bytes(text): text})
        for expression in ("GPL-3.0", "MIT AND GPL-3.0", "(MIT OR GPL-3.0) AND Zlib",
                           "Apache-2.0 WITH LLVM-exception", "GPL-3.0 WITH Classpath-exception-2.0 OR GPL-2.0"):
            with self.subTest(expression=expression):
                with self.assertRaisesRegex(refresh.RefreshError, "outside the permissive set"):
                    attempt(expression)


class CanonicalLicenceText(unittest.TestCase):
    key = ("emoji", "1.0.0")
    revision = "e" * 40
    repository = "https://github.com/upstream/emoji/"
    none_stated = "Copyright (c) the emoji authors (https://github.com/upstream/emoji)"

    def row(self, expression="MIT"):
        return {"name": "emoji", "version": "1.0.0", "source": SOURCE,
                "license_expression": expression, "windows_notice_population": False,
                "notice_references": [],
                "vcs": {"git": {"sha1": self.revision}, "path_in_vcs": ""}}

    def manifest(self, expression="MIT"):
        return (f'[package]\nname="emoji"\nversion="1.0.0"\nlicense="{expression}"\n'
                f'authors=["Someone Else"]\nrepository="{self.repository}"\n').encode()

    def archive(self, scratch, expression="MIT", extra=()):
        """`extra` holds member names (with placeholder bytes) or (name, bytes) pairs."""
        archive = Path(scratch) / "source.tar.gz"
        members = {"Cargo.toml": self.manifest(expression), "README.md": b"source\n",
                   "src/lib.rs": b"source\n"}
        for item in extra:
            name, data = item if isinstance(item, tuple) else (item, b"source\n")
            members[name] = data
        with tarfile.open(archive, "w:gz") as tar:
            for member, data in members.items():
                info = tarfile.TarInfo("vendor/emoji-1.0.0/" + member)
                info.size = len(data)
                tar.addfile(info, io.BytesIO(data))
        return archive

    def upstream(self, paths=("Cargo.toml", "README.md", "src/lib.rs"), texts=None):
        texts = texts or {}
        tree = {"truncated": False, "tree": [
            {"path": path, "type": "blob",
             "sha": refresh.git_blob_sha1(texts[path]) if path in texts else "1" * 40}
            for path in paths
        ]}
        base = f"https://raw.githubusercontent.com/upstream/emoji/{self.revision}/"
        responses = {
            f"https://api.github.com/repos/upstream/emoji/git/trees/{self.revision}?recursive=1":
                json.dumps(tree).encode(),
            **{base + path: data for path, data in texts.items()},
        }
        return lambda url: (200, responses[url])

    def promote(self, archive, canonical, fetch=None, row=None, **kwargs):
        return refresh.promote_notice_rows(
            archive, [row or self.row()], fetch=fetch or self.upstream(), canonical=canonical, **kwargs
        )

    def test_embedded_mit_template_matches_committed_mit_texts(self):
        root = Path(refresh.__file__).resolve().parent.parent
        index = json.loads((root / refresh.INDEX_RELATIVE_PATH).read_text())
        notices = (root / refresh.NOTICES_RELATIVE_PATH).read_bytes()
        template = refresh.CANONICAL_LICENCE_TEMPLATES["MIT"]["text"]
        head, _, tail = template.partition(refresh.CANONICAL_COPYRIGHT_PLACEHOLDER.encode())
        matches = []
        for span in index["notice_texts"]:
            text = notices[span["byte_start_inclusive"]:span["byte_end_exclusive"]]
            if text.startswith(head) and text.endswith(tail):
                line = text[len(head):len(text) - len(tail)]
                if line.startswith(b"Copyright ") and b"\n" not in line:
                    matches.append(line)
        self.assertTrue(matches)

    def test_none_stated_line_is_built_from_the_repository(self):
        with tempfile.TemporaryDirectory() as scratch:
            archive = self.archive(scratch)
            with self.assertRaisesRegex(refresh.RefreshError, "publishes no licence text"):
                self.promote(archive, {})
            rows, texts = self.promote(archive, {self.key: None})
        (reference,) = rows[0]["notice_references"]
        _, expected = refresh.compose_canonical_licence_text("MIT", self.none_stated)
        self.assertEqual(texts, {refresh.sha256_bytes(expected): expected})
        self.assertIn(b"\n\n" + self.none_stated.encode() + b"\n\n", expected)
        self.assertTrue(expected.startswith(b"MIT License\n\n"))
        self.assertEqual((reference["sha256"], reference["bytes"]), (refresh.sha256_bytes(expected), len(expected)))
        self.assertEqual(reference["source"], {
            "copyright_line": self.none_stated,
            "copyright_source": "none stated",
            "declaration": "MIT",
            "kind": "canonical-license-text",
            "license_identifier": "MIT",
            "repository": self.repository,
            "template_reference_url": "https://spdx.org/licenses/MIT.html",
            "template_sha256": refresh.CANONICAL_LICENCE_TEMPLATES["MIT"]["sha256"],
            "upstream_revision_without_text": self.revision,
        })
        self.assertTrue(rows[0]["windows_notice_population"])
        self.assertEqual(rows[0]["notice_status"], "texts-acquired")

    def test_stated_line_and_its_source_are_recorded(self):
        stated = ("README.md line 3: (c) 2017 A. Author", "Copyright (c) 2017 A. Author")
        with tempfile.TemporaryDirectory() as scratch:
            rows, texts = self.promote(self.archive(scratch), {self.key: stated})
        source = rows[0]["notice_references"][0]["source"]
        self.assertEqual((source["copyright_source"], source["copyright_line"]), stated)
        (text,) = texts.values()
        self.assertIn(b"\n\nCopyright (c) 2017 A. Author\n\n", text)
        self.assertNotIn(b"<copyright holders>", text)

    def test_a_text_anywhere_refuses_the_admission(self):
        licence = b"MIT License\n\nCopyright (c) upstream\n"
        with tempfile.TemporaryDirectory() as scratch:
            archive = self.archive(scratch)
            with self.assertRaisesRegex(refresh.RefreshError, "not needed"):
                self.promote(archive, {self.key: None},
                             self.upstream(("Cargo.toml", "LICENSE"), {"LICENSE": licence}))
            with self.assertRaisesRegex(refresh.RefreshError, "not needed"):
                self.promote(archive, {self.key: None}, self.upstream(
                    ("Cargo.toml", "LICENSES/MIT.txt"), {"LICENSES/MIT.txt": licence}))
            for path in ("other/LICENSE-MIT", "LICENSES/old/MIT.txt", "MIT-LICENSE.txt",
                         "docs/mit.txt", "UNLICENSE", "Apache-2.0.md", "GPL-3.0.txt",
                         "licenses/apache.txt"):
                with self.subTest(upstream=path):
                    with self.assertRaisesRegex(refresh.RefreshError, "upstream holds licence material"):
                        self.promote(archive, {self.key: None}, self.upstream(("Cargo.toml", path)))
            for member in ("COPYRIGHT", "MIT-LICENSE", "mit.txt", "UNLICENSE", "ISC",
                           "Apache-2.0.txt", "docs/NOTICE.md", "LICENSES/extra.txt",
                           "GPL-3.0.txt", "gpl.txt", "LGPL-2.1", "AGPL-3.0", "MPL-2.0.txt",
                           "EULA.txt", "licenses/apache.txt", "GPL-2.0-or-later.txt",
                           "CC-BY-SA-4.0.txt"):
                with self.subTest(archive=member):
                    with self.assertRaisesRegex(refresh.RefreshError, "in its crate archive"):
                        self.promote(self.archive(scratch, extra=(member,)), {self.key: None})
            row = self.row()
            row["notice_references"] = [{"bytes": len(b"source\n"), "sha256": refresh.sha256_bytes(b"source\n"),
                                         "source": {"kind": "cargo-registry-archive", "member": "README.md"}}]
            with self.assertRaisesRegex(refresh.RefreshError, "not needed"):
                self.promote(archive, {self.key: None}, row=row)
        for source in ("src/zlib.rs", "src/gpl.rs", "README.md", "RELEASE.md", "tests/lib.rs"):
            self.assertFalse(refresh.canonical_guard_licence_member(source), source)

    def test_only_one_permissive_licence_with_a_held_text_is_admitted(self):
        for expression, message in (
            ("MIT OR Apache-2.0", "single licence identifier"),
            ("MIT/Apache-2.0", "single licence identifier"),
            ("MIT AND ISC", "single licence identifier"),
            ("GPL-3.0-only", "not permissive"),
            ("ISC", "no canonical text for 'ISC' yet"),
        ):
            with self.subTest(expression):
                package = {"name": "emoji", "version": "1.0.0", "license": expression,
                           "repository": self.repository}
                with self.assertRaisesRegex(refresh.RefreshError, message):
                    refresh.canonical_licence_reference(
                        package, {"Cargo.toml": b"[package]", "src/lib.rs": b"source"},
                        {"git": {"sha1": self.revision}}, None, self.upstream(),
                    )
        with tempfile.TemporaryDirectory() as scratch:
            with self.assertRaisesRegex(refresh.RefreshError, "single licence identifier"):
                self.promote(self.archive(scratch, "MIT OR Apache-2.0"), {self.key: None},
                             row=self.row("MIT OR Apache-2.0"))

    def test_binaries_and_vendored_trees_refuse(self):
        for extra in ("prebuilt/libemoji.a", "lib/emoji.dll", "libemoji.so.1",
                      "src/blob.wasm", "assets/data.zip", "assets/data.bin",
                      "assets/data.tgz", "assets/data.xz", "assets/data.bz2", "assets/data.zst",
                      "assets/data.7z", "assets/data.rar", "assets/setup.msi", "assets/pkg.deb",
                      "assets/pkg.rpm", ("assets/zipped", b"PK\x03\x04"), ("assets/gzipped", b"\x1f\x8b\x08"),
                      ("assets/xzipped", b"\xfd7zXZ\x00"), ("assets/sevenzip", b"7z\xbc\xaf\x27"),
                      ("assets/installer", b"\xd0\xcf\x11\xe0\xa1"),
                      "third_party/zlib/inflate.c", "vendor/other/lib.rs",
                      ("assets/elf", b"\x7fELF\x02\x01"), ("assets/pe", b"MZ\x90\x00"),
                      ("assets/macho", b"\xcf\xfa\xed\xfe\x07"), ("assets/macho-be", b"\xfe\xed\xfa\xce"),
                      ("assets/fat", b"\xca\xfe\xba\xbe"), ("assets/module", b"\x00asm\x01"),
                      ("assets/archive", b"!<arch>\n")):
            with self.subTest(extra), tempfile.TemporaryDirectory() as scratch:
                with self.assertRaisesRegex(refresh.RefreshError, "authors' own source"):
                    self.promote(self.archive(scratch, extra=(extra,)), {self.key: None})

    def test_operands_are_explicit_well_formed_unique_and_matched(self):
        line = "Copyright (c) 2017 A. Author"
        self.assertEqual(
            refresh.parse_canonical_admissions(["emoji@1.0.0", "other@0.1.0"],
                                               [["other@0.1.0", "README.md line 3", line]],
                                               ["emoji@1.0.0"]),
            {("emoji", "1.0.0"): None, ("other", "0.1.0"): ("README.md line 3", line)},
        )
        stated = [["emoji@1.0.0", "README.md", line]]
        for admissions, copyrights, none, message in (
            (["emoji"], [], [], "NAME@VERSION"),
            (["emoji@1.0.0", "emoji@1.0.0"], [], ["emoji@1.0.0"], "twice"),
            (["emoji@1.0.0"], [], [], "need either"),
            ([], stated, [], "no --admit-canonical-licence-text"),
            ([], [], ["emoji@1.0.0"], "no --admit-canonical-licence-text"),
            (["emoji@1.0.0"], stated * 2, [], "more than once"),
            (["emoji@1.0.0"], [], ["emoji@1.0.0"] * 2, "more than once"),
            (["emoji@1.0.0"], stated, ["emoji@1.0.0"], "more than once"),
            (["emoji@1.0.0"], [["emoji@1.0.0", "", line]], [], "source"),
            (["emoji@1.0.0"], [["emoji@1.0.0", "none stated", line]], [], "source"),
            (["emoji@1.0.0"], [["emoji@1.0.0", "README.md x", line]], [], "printable"),
            (["emoji@1.0.0"], [["emoji@1.0.0", line, "README.md"]], [], "begin 'Copyright '"),
            (["emoji@1.0.0"], [["emoji@1.0.0", "README.md", line + "\nmore"]], [], "printable"),
            (["emoji@1.0.0"], [["emoji@1.0.0", "README.md", line + " "]], [], "printable"),
            (["emoji@1.0.0"], [["emoji@1.0.0", "README.md", line + "\x85"]], [], "printable"),
            (["emoji@1.0.0"], [["emoji@1.0.0", "README.md", line + "\x7f"]], [], "printable"),
        ):
            with self.subTest(admissions=admissions, copyrights=copyrights, none=none):
                with self.assertRaisesRegex(refresh.RefreshError, message):
                    refresh.parse_canonical_admissions(admissions, copyrights, none)
        self.assertEqual(refresh.main([
            "--prior-archive", "unused.tar.gz",
            "--canonical-copyright", "emoji@1.0.0", "README.md", line,
        ]), 1)

    def test_admission_must_be_a_promotion_without_the_apache_review(self):
        missing = Path("/nonexistent")
        for promotions, standard, message in (
            (frozenset(), frozenset(), "emoji@1.0.0 is not an admitted closure promotion"),
            (frozenset({self.key}), frozenset({self.key}),
             "emoji@1.0.0 is also named for the standard Apache text"),
        ):
            with self.subTest(message):
                with self.assertRaisesRegex(refresh.RefreshError, message):
                    refresh.refresh(missing, missing, None, missing, promotions=promotions,
                                    standard_apache=standard, canonical_texts={self.key: None})

    def full_refresh(self, expression="MIT", crate_text=None, canonical=True):
        """Promote emoji through `refresh()`: by the canonical text, or by
        `crate_text`, a LICENSE its crate archive publishes."""
        checksum = "c" * 64
        emoji = {**package("emoji", source=SOURCE), "checksum": checksum}
        # A package no binary reaches keeps the selected population a proper subset.
        kept = {**package("kept", source=SOURCE), "checksum": "d" * 64}

        def lock(reached):
            edge = 'dependencies=["emoji"]\n' if reached else ""
            return ('version=4\n[[package]]\nname="app"\nversion="1.0.0"\n' + edge + "".join(
                f'[[package]]\nname="{p["name"]}"\nversion="1.0.0"\nsource="{SOURCE}"\nchecksum="{p["checksum"]}"\n'
                for p in (emoji, kept))).encode()

        def metadata(reached):
            edge = {"name": "emoji", "pkg": "emoji", "dep_kinds": [{"kind": None}]}
            return {"packages": [{**package("app"), "id": "app", "source": None}, {**emoji, "id": "emoji"},
                                 {**kept, "id": "kept"}],
                    "resolve": {"nodes": [{"id": "app", "features": [], "deps": [edge] if reached else []},
                                          {"id": "emoji", "features": [], "deps": []},
                                          {"id": "kept", "features": [], "deps": []}]}}

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            distribution = root / "core/distribution"
            distribution.mkdir(parents=True)
            (root / "core/Cargo.toml").write_text("[workspace]\nmembers=[]\n")
            (distribution / "shipped-core-features.txt").write_text("")
            (distribution / "inventory.toml").write_text('[[entry]]\nkind="bin"\npackage="app"\ntargets=["windows-x86_64"]\n')
            (root / refresh.LOCK_RELATIVE_PATH).write_bytes(lock(True))
            vcs = json.dumps({"git": {"sha1": self.revision}, "path_in_vcs": ""}).encode()
            for row, files in (
                (emoji, {"Cargo.toml": self.manifest(expression), "src/lib.rs": b"source\n", ".cargo_vcs_info.json": vcs,
                         **({"LICENSE": crate_text} if crate_text is not None else {})}),
                (kept, {"Cargo.toml": b'[package]\nname="kept"\nversion="1.0.0"\n', "LICENSE": b"kept licence\n"}),
            ):
                directory = root / f"vendor/{row['name']}-1.0.0"
                for name, content in files.items():
                    (directory / name).parent.mkdir(parents=True, exist_ok=True)
                    (directory / name).write_bytes(content)
                (directory / ".cargo-checksum.json").write_text(json.dumps(
                    {"package": row["checksum"], "files": {n: refresh.sha256_bytes(b) for n, b in files.items()}}))
            rows, members, _ = refresh.added_package_rows(
                [emoji, kept], {self.key: {"license": expression, "repository": self.repository},
                                ("kept", "1.0.0"): {"license": "MIT"}}, root / "vendor")
            notices, spans = refresh.render_notices({})
            (root / refresh.NOTICES_RELATIVE_PATH).write_bytes(notices)
            archive = root / "prior.tar.gz"
            archive_members = {"Cargo.lock": lock(False), **members, refresh.GRAPH_MEMBER_NAME:
                               json.dumps({"graph": refresh.normalize_graph(metadata(False))}).encode()}
            with tarfile.open(archive, "w:gz") as tar:
                for name, content in archive_members.items():
                    info = tarfile.TarInfo(name)
                    info.size = len(content)
                    tar.addfile(info, io.BytesIO(content))
            index = {"packages": rows, "notices_sha256": refresh.sha256_bytes(notices), "notice_texts": spans,
                     "cargo_lock_sha256": refresh.sha256_bytes(lock(False)),
                     "population": {"source_sha256": refresh.external_population_sha256([emoji, kept]),
                                    "source_package_count": 2, "windows_notice_package_count": 0},
                     "dependency_source_companion": {"filename": archive.name, "bytes": archive.stat().st_size,
                                                     "sha256": refresh.sha256_file(archive)}}
            (root / refresh.INDEX_RELATIVE_PATH).write_text(json.dumps(index))
            original = refresh.promote_notice_rows
            with patch.object(refresh, "query_cargo_metadata", return_value=metadata(True)), \
                 patch.object(refresh, "run_cargo_vendor", side_effect=AssertionError("vendor forbidden")), \
                 patch.object(refresh, "promote_notice_rows",
                              side_effect=lambda *a, **kw: original(*a, fetch=self.upstream(), **kw)):
                result = refresh.refresh(root, archive, None, root / "out", promotions=frozenset({self.key}),
                                         canonical_texts={self.key: None} if canonical else None)
        return result, next(row for row in result["new_index"]["packages"] if row["name"] == "emoji")

    def test_full_refresh_promotes_with_the_canonical_text(self):
        result, row = self.full_refresh()
        self.assertEqual(result["report"]["licence_elections"], [])
        (reference,) = row["notice_references"]
        self.assertTrue(row["windows_notice_population"])
        self.assertEqual(
            (reference["source"]["kind"], reference["source"]["copyright_line"], reference["source"]["copyright_source"]),
            ("canonical-license-text", self.none_stated, "none stated"),
        )
        _, expected = refresh.compose_canonical_licence_text("MIT", self.none_stated)
        self.assertEqual(result["new_notices"], refresh.render_notices({refresh.sha256_bytes(expected): expected})[0])

    def test_full_refresh_reports_a_named_promotions_licence_election(self):
        expression = "CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception"
        text = b"CC0 1.0 Universal\n"
        result, row = self.full_refresh(expression, crate_text=text, canonical=False)
        self.assertTrue(row["windows_notice_population"])
        self.assertEqual(result["report"]["promoted_existing_packages"], [row["identity"]])
        self.assertEqual(result["report"]["licence_elections"], [
            {"identity": row["identity"], "license_expression": expression, "elected": "CC0-1.0"},
        ])
        self.assertEqual(result["new_notices"], refresh.render_notices({refresh.sha256_bytes(text): text})[0])

    def test_an_upgrade_of_a_crate_with_a_reviewed_text_refuses_cleanly(self):
        upgrade = RegistryUpgrade()
        for kind in ("canonical-license-text", "upstream-declaration-linked-canonical-license"):
            with self.subTest(kind), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, data, _ = upgrade.fixture(root)
                index_path = root / refresh.INDEX_RELATIVE_PATH
                index = json.loads(index_path.read_text())
                reference = index["packages"][0]["notice_references"][0]
                reference["source"] = {"kind": kind, "source_url": "https://example.invalid/licence"}
                index_path.write_text(json.dumps(index))
                with patch.object(refresh, "query_cargo_metadata", return_value=metadata), \
                     patch.object(refresh, "run_cargo_vendor", side_effect=AssertionError("vendor forbidden")):
                    with self.assertRaisesRegex(refresh.RefreshError, r"digest@1\.0\.1 needs its own licence review"):
                        refresh.refresh(root, archive, None, root / "out")


class AddedWorkspaceCrate(unittest.TestCase):
    def locks(self):
        extra = package("webview", source=SOURCE)
        extra["checksum"] = "c" * 64
        old = {"package": [package("app"), package("digest", source=SOURCE)]}
        new = copy.deepcopy(old)
        new["package"] += [package("shell", dependencies=["app", "digest", "webview"]), extra]
        return old, new, frozenset({("webview", "1.0.0", SOURCE)})

    def test_declared_crate_with_resolvable_edges_is_admitted(self):
        old, new, added = self.locks()
        self.assertEqual(
            refresh.workspace_version_or_existing_dependency_edge_delta(
                old, new, external_unchanged=True, added=added,
                declared_workspace=frozenset({"app", "shell"}),
            ),
            ["added:shell"],
        )

    def test_undeclared_crate_refuses(self):
        old, new, added = self.locks()
        with self.assertRaisesRegex(refresh.RefreshError, "crate was added"):
            refresh.workspace_version_or_existing_dependency_edge_delta(
                old, new, external_unchanged=True, added=added,
                declared_workspace=frozenset({"app"}),
            )

    def test_edge_to_an_unaccounted_package_refuses(self):
        old, new, _ = self.locks()
        with self.assertRaisesRegex(refresh.RefreshError, "added workspace crate"):
            refresh.workspace_version_or_existing_dependency_edge_delta(
                old, new, external_unchanged=True,
                declared_workspace=frozenset({"app", "shell"}),
            )

    def test_existing_crate_may_take_an_edge_to_the_new_crate(self):
        old, new, added = self.locks()
        new["package"][0]["dependencies"] = ["shell"]
        new["package"][2]["dependencies"] = ["digest", "webview"]
        self.assertEqual(
            refresh.workspace_version_or_existing_dependency_edge_delta(
                old, new, external_unchanged=True, added=added,
                declared_workspace=frozenset({"app", "shell"}),
            ),
            ["added:shell", "app"],
        )


class InClosureNoticeTexts(unittest.TestCase):
    mit = b"MIT License\n\nCopyright (c) upstream\n"

    def vendor(self, root, licence=None):
        import json
        import pathlib

        directory = pathlib.Path(root) / "webview-1.0.0"
        (directory / "src").mkdir(parents=True)
        (directory / "src" / "lib.rs").write_text("")
        (directory / ".cargo_vcs_info.json").write_text(json.dumps(
            {"git": {"sha1": "a" * 40}, "path_in_vcs": "crates/webview"}
        ))
        if licence is not None:
            (directory / "LICENSE-MIT").write_bytes(licence)
        return pathlib.Path(root)

    def rows(self, vendor_root, fetch=None, declared="MIT", standard_apache=frozenset()):
        lock_row = package("webview", source=SOURCE)
        lock_row["checksum"] = "c" * 64
        metadata = {("webview", "1.0.0"): {
            "license": declared, "repository": "https://github.com/upstream/webview-rs",
        }}
        return refresh.added_package_rows(
            [lock_row], metadata, vendor_root,
            in_closure=frozenset({("webview", "1.0.0")}),
            fetch=fetch or self.fail_fetch, standard_apache=standard_apache,
        )

    def upstream_with(self, texts):
        """An upstream that has these files beside the crate's manifest."""
        import json

        tree = {"truncated": False, "tree": [
            {"path": "crates/webview/Cargo.toml", "type": "blob", "sha": "1" * 40},
            *({"path": path, "type": "blob", "sha": refresh.git_blob_sha1(data)}
              for path, data in texts.items()),
        ]}
        responses = {
            "https://api.github.com/repos/upstream/webview-rs/git/trees/"
            + "a" * 40 + "?recursive=1": json.dumps(tree).encode(),
            **{"https://raw.githubusercontent.com/upstream/webview-rs/"
               + "a" * 40 + "/" + path: data for path, data in texts.items()},
        }
        return lambda url: (200, responses[url])

    def fail_fetch(self, url):
        self.fail(f"unexpected fetch of {url}")

    def upstream(self, served=None):
        import json

        blob = refresh.git_blob_sha1(self.mit)
        tree = {"truncated": False, "tree": [
            {"path": "crates/webview/Cargo.toml", "type": "blob", "sha": "1" * 40},
            {"path": "crates/webview", "type": "tree", "sha": "2" * 40},
            {"path": "LICENSE", "type": "blob", "sha": blob},
            {"path": "README.md", "type": "blob", "sha": "3" * 40},
        ]}
        responses = {
            "https://api.github.com/repos/upstream/webview-rs/git/trees/"
            + "a" * 40 + "?recursive=1": json.dumps(tree).encode(),
            "https://raw.githubusercontent.com/upstream/webview-rs/"
            + "a" * 40 + "/LICENSE": served if served is not None else self.mit,
        }
        return lambda url: (200, responses[url])

    def test_archive_licence_becomes_a_population_row_and_a_notice_text(self):
        import tempfile

        with tempfile.TemporaryDirectory() as root:
            rows, members, texts = self.rows(self.vendor(root, self.mit))
        self.assertTrue(rows[0]["windows_notice_population"])
        self.assertEqual(rows[0]["notice_status"], "texts-acquired")
        self.assertEqual(
            [r["source"]["kind"] for r in rows[0]["notice_references"]],
            ["cargo-registry-archive"],
        )
        self.assertEqual(texts, {refresh.sha256_bytes(self.mit): self.mit})
        self.assertIn("vendor/webview-1.0.0/LICENSE-MIT", members)

    def test_reuse_licenses_directory_texts_are_the_crates_own(self):
        import tempfile

        apache = b"Apache License\nVersion 2.0, January 2004\n"
        with tempfile.TemporaryDirectory() as root:
            vendor_root = self.vendor(root)
            reuse = vendor_root / "webview-1.0.0" / "LICENSES"
            (reuse / "nested").mkdir(parents=True)
            (reuse / "Apache-2.0.txt").write_bytes(apache)
            (reuse / "MIT.txt").write_bytes(self.mit)
            (reuse / "nested" / "Other.txt").write_bytes(b"not read")
            rows, members, texts = self.rows(vendor_root)
        self.assertEqual(rows[0]["notice_status"], "texts-acquired")
        self.assertEqual(
            [(r["source"]["kind"], r["source"]["member"]) for r in rows[0]["notice_references"]],
            [("cargo-registry-archive", "LICENSES/Apache-2.0.txt"),
             ("cargo-registry-archive", "LICENSES/MIT.txt")],
        )
        self.assertEqual(texts, {
            refresh.sha256_bytes(apache): apache,
            refresh.sha256_bytes(self.mit): self.mit,
        })
        self.assertIn("vendor/webview-1.0.0/LICENSES/MIT.txt", members)

    def test_crate_without_a_licence_takes_its_pinned_upstream_text(self):
        import tempfile

        with tempfile.TemporaryDirectory() as root:
            rows, _, texts = self.rows(self.vendor(root), self.upstream())
        (reference,) = rows[0]["notice_references"]
        self.assertEqual(reference["source"]["kind"], "pinned-upstream-git-blob")
        self.assertEqual(reference["source"]["member"], "LICENSE")
        self.assertEqual(reference["source"]["revision"], "a" * 40)
        self.assertEqual(reference["source"]["git_blob_sha1"], refresh.git_blob_sha1(self.mit))
        self.assertEqual(texts, {refresh.sha256_bytes(self.mit): self.mit})

    def test_upstream_reuse_licenses_directory_is_read_when_nothing_is_beside_it(self):
        import tempfile

        apache = b"Apache License\nVersion 2.0, January 2004\n"
        reuse = {"LICENSES/Apache-2.0.txt": apache, "LICENSES/MIT.txt": self.mit}
        for more, expected in (
            ({}, sorted(reuse)),
            ({"LICENSES/old/MIT.txt": b"not read"}, sorted(reuse)),
            # The crate's own come first, and so does a licence file beside it.
            ({"crates/webview/LICENSES/MIT.txt": self.mit}, ["crates/webview/LICENSES/MIT.txt"]),
            ({"LICENSE": self.mit}, ["LICENSE"]),
        ):
            with self.subTest(more=list(more)), tempfile.TemporaryDirectory() as root:
                rows, _, texts = self.rows(self.vendor(root), self.upstream_with(reuse | more))
                references = rows[0]["notice_references"]
                self.assertEqual([r["source"]["member"] for r in references], expected)
                self.assertEqual({r["source"]["kind"] for r in references}, {"pinned-upstream-git-blob"})
                self.assertEqual(set(texts), {r["sha256"] for r in references})

    def test_a_named_addition_without_any_text_takes_the_standard_apache_one(self):
        import tempfile
        from unittest import mock

        apache = b"Apache License\nVersion 2.0, January 2004\n"
        named = {"standard_apache": frozenset({("webview", "1.0.0")}), "declared": "MIT OR Apache-2.0"}

        def fetch(upstream):
            return lambda url: (
                (200, apache) if url == "https://www.apache.org/licenses/LICENSE-2.0.txt" else upstream(url)
            )

        real = refresh.sha256_bytes
        digest = "cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30"
        with mock.patch.object(refresh, "sha256_bytes", lambda data: digest if data == apache else real(data)):
            none = fetch(self.upstream_with({}))
            with tempfile.TemporaryDirectory() as root:
                rows, _, texts = self.rows(self.vendor(root), none, **named)
            (reference,) = rows[0]["notice_references"]
            self.assertEqual(reference["source"]["kind"], "standard-license-text")
            self.assertEqual(reference["source"]["declaration"], "MIT OR Apache-2.0")
            self.assertEqual((rows[0]["notice_status"], texts), ("texts-acquired", {digest: apache}))
            # Not without its name, nor beside a text of its own, wherever that is.
            with tempfile.TemporaryDirectory() as root:
                with self.assertRaisesRegex(refresh.RefreshError, "publishes no licence text"):
                    self.rows(self.vendor(root), none, declared="MIT OR Apache-2.0")
            with tempfile.TemporaryDirectory() as root:
                with self.assertRaisesRegex(refresh.RefreshError, "requires an absent text"):
                    self.rows(self.vendor(root), none, **named | {"declared": "MIT"})
            with tempfile.TemporaryDirectory() as root:
                with self.assertRaisesRegex(refresh.RefreshError, "requires an absent text"):
                    self.rows(self.vendor(root, self.mit), none, **named)
            for path in ("LICENSE", "LICENSES/MIT.txt", "docs/mit.txt"):
                with self.subTest(upstream=path), tempfile.TemporaryDirectory() as root:
                    with self.assertRaisesRegex(refresh.RefreshError, "requires an absent text"):
                        self.rows(self.vendor(root), fetch(self.upstream_with({path: self.mit})), **named)

    def test_upstream_licence_name_with_surrounding_space_is_found_and_quoted(self):
        import json
        import tempfile

        blob = refresh.git_blob_sha1(self.mit)
        tree = {"truncated": False, "tree": [
            {"path": "crates/webview/Cargo.toml", "type": "blob", "sha": "1" * 40},
            {"path": " LICENSE", "type": "blob", "sha": blob},
        ]}
        responses = {
            "https://api.github.com/repos/upstream/webview-rs/git/trees/"
            + "a" * 40 + "?recursive=1": json.dumps(tree).encode(),
            "https://raw.githubusercontent.com/upstream/webview-rs/"
            + "a" * 40 + "/%20LICENSE": self.mit,
        }
        with tempfile.TemporaryDirectory() as root:
            rows, _, texts = self.rows(self.vendor(root), lambda url: (200, responses[url]))
        (reference,) = rows[0]["notice_references"]
        self.assertEqual(reference["source"]["member"], " LICENSE")
        self.assertTrue(reference["source"]["source_url"].endswith("/%20LICENSE"))
        self.assertEqual(texts, {refresh.sha256_bytes(self.mit): self.mit})

    def test_upstream_text_that_does_not_match_its_blob_refuses(self):
        import tempfile

        with tempfile.TemporaryDirectory() as root:
            with self.assertRaisesRegex(refresh.RefreshError, "does not hash to the blob"):
                self.rows(self.vendor(root), self.upstream(served=self.mit + b"tampered"))

    def test_outside_closure_row_takes_no_notice_text(self):
        import tempfile

        lock_row = package("webview", source=SOURCE)
        lock_row["checksum"] = "c" * 64
        with tempfile.TemporaryDirectory() as root:
            rows, _, texts = refresh.added_package_rows(
                [lock_row], {("webview", "1.0.0"): {"license": "MIT"}},
                self.vendor(root, self.mit), fetch=self.fail_fetch,
            )
        self.assertFalse(rows[0]["windows_notice_population"])
        self.assertEqual(texts, {})


class RegistryRemoval(unittest.TestCase):
    """A checksummed registry removal is admitted while the closure only loses
    named packages; a removed package inside it must be named."""

    digest = f"digest@1.0.0 ({SOURCE})"
    pdf = f"pdf@1.0.0 ({SOURCE})"
    padding = f"padding@1.0.0 ({SOURCE})"

    def removed(self, name="pdf"):
        row = package(name, source=SOURCE)
        row["checksum"] = "c" * 64
        return row

    def graphs(self, padding_in_closure=False):
        edge = lambda key, kind=None: {"pkg": key, "dep_kinds": [{"kind": kind}]}
        old = {
            "workspace:app": {"deps": [edge(self.digest), edge(self.pdf, "dev")]},
            self.digest: {"deps": [edge(self.padding)] if padding_in_closure else []},
            self.pdf: {"deps": [edge(self.padding)]},
            self.padding: {"deps": []},
        }
        new = {
            "workspace:app": {"deps": [edge(self.digest)]},
            self.digest: {"deps": []},
        }
        return old, new

    def test_removal_only_is_split_off_and_survivors_classify_unchanged(self):
        before = [package("digest", source=SOURCE), self.removed(), self.removed("padding")]
        after = [before[0]]
        surviving, removed = refresh.split_registry_removals(before, after)
        self.assertEqual((surviving, removed), (after, [before[2], before[1]]))
        self.assertEqual(refresh.classify_external_delta(surviving, after), ([], []))

    def test_mixed_or_unchecksummed_removal_is_not_split_and_still_refuses(self):
        git = "git+https://example.invalid/x?tag=v1#" + "a" * 40
        added = self.removed("resolver")
        for before, after in (
            ([package("digest", source=SOURCE), self.removed()], [package("digest", source=SOURCE), added]),
            ([package("digest", source=SOURCE), package("pdf", source=git)], [package("digest", source=SOURCE)]),
            ([package("pdf", version="1.0.0", source=SOURCE)], [package("pdf", version="2.0.0", source=SOURCE)]),
        ):
            self.assertEqual(refresh.split_registry_removals(before, after), (before, []))
            with self.assertRaisesRegex(refresh.RefreshError, "removed or upgraded"):
                refresh.classify_external_delta(before, after)

    def test_workspace_edge_to_a_removed_package_is_admitted(self):
        old = {"package": [package("app", dependencies=["digest", "pdf"]),
                           package("digest", source=SOURCE), self.removed()]}
        new = {"package": [package("app", dependencies=["digest"]), package("digest", source=SOURCE)]}
        ids = frozenset({("pdf", "1.0.0", SOURCE)})
        self.assertEqual(
            refresh.workspace_version_or_existing_dependency_edge_delta(
                old, new, external_unchanged=False, removed=ids
            ),
            ["app"],
        )
        with self.assertRaisesRegex(refresh.RefreshError, "changed beyond"):
            refresh.workspace_version_or_existing_dependency_edge_delta(
                old, new, external_unchanged=False
            )

    def test_removal_outside_the_closure_is_admitted(self):
        old, new = self.graphs()
        self.assertEqual(
            refresh.require_explained_notice_closure(
                old, new, ["app"], removed=frozenset({self.pdf, self.padding})
            ),
            frozenset(),
        )

    def test_unnamed_removal_inside_the_closure_refuses(self):
        old, new = self.graphs(padding_in_closure=True)
        with self.assertRaisesRegex(refresh.RefreshError, "--admit-closure-removal"):
            refresh.require_explained_notice_closure(
                old, new, ["app"], removed=frozenset({self.pdf, self.padding})
            )

    def test_named_removal_inside_the_closure_is_admitted_and_stale_name_refuses(self):
        old, new = self.graphs(padding_in_closure=True)
        removed = frozenset({self.pdf, self.padding})
        self.assertEqual(
            refresh.require_explained_notice_closure(
                old, new, ["app"], removed=removed, admitted_removals=frozenset({self.padding})
            ),
            frozenset(),
        )
        old, new = self.graphs()
        with self.assertRaisesRegex(refresh.RefreshError, "did not leave"):
            refresh.require_explained_notice_closure(
                old, new, ["app"], removed=removed, admitted_removals=frozenset({self.padding})
            )

    def test_surviving_package_leaving_the_closure_still_refuses(self):
        old, new = self.graphs()
        new["workspace:app"]["deps"] = []
        with self.assertRaisesRegex(refresh.RefreshError, "notice closure changed"):
            refresh.require_explained_notice_closure(
                old, new, ["app"], removed=frozenset({self.pdf, self.padding}),
                admitted_removals=frozenset({self.digest}),
            )

    def test_named_surviving_package_may_leave_the_closure_alongside_a_removal(self):
        old, new = self.graphs()
        new["workspace:app"]["deps"] = []
        removed = frozenset({self.pdf, self.padding})
        self.assertEqual(
            refresh.require_explained_notice_closure(
                old, new, ["app"], removed=removed, departed=frozenset({self.digest}),
            ),
            frozenset(),
        )
        old, new = self.graphs()
        with self.assertRaisesRegex(refresh.RefreshError, "did not leave"):
            refresh.require_explained_notice_closure(
                old, new, ["app"], removed=removed, departed=frozenset({self.digest}),
            )
        with self.assertRaisesRegex(refresh.RefreshError, "lock removes them"):
            refresh.require_explained_notice_closure(
                old, new, ["app"], removed=removed, departed=frozenset({self.pdf}),
            )

    def test_reviewed_mixed_move_splits_removals_from_disjoint_additions(self):
        added = self.removed("resolver")
        before = [package("digest", source=SOURCE), self.removed()]
        after = [package("digest", source=SOURCE), added]
        self.assertEqual(refresh.split_registry_removals(before, after), (before, []))
        surviving, removed = refresh.split_registry_removals(before, after, allow_additions=True)
        self.assertEqual((surviving, removed), ([before[0]], [before[1]]))
        self.assertEqual(refresh.classify_external_delta(surviving, after), ([], [added]))
        self.assertEqual(refresh.split_registry_upgrades(before, after, allow_disjoint=True), [])
        with self.assertRaisesRegex(refresh.RefreshError, "cannot mix"):
            refresh.split_registry_upgrades(before, after)
        same_name = {**self.removed(), "version": "2.0.0"}
        with self.assertRaises(refresh.RefreshError):
            refresh.split_registry_upgrades(before, [before[0], same_name, added], allow_disjoint=True)

    def test_departed_row_leaves_the_population_and_orphans_only_named_texts(self):
        index = self.index()
        index["path_dependencies"] = []
        texts = {"a" * 64, "b" * 64}
        rows = [self.removed("padding")]
        lost = frozenset({self.padding})
        departed = frozenset({self.digest})
        with self.assertRaisesRegex(refresh.RefreshError, "referenced by no"):
            refresh.removed_index_identities(index, rows, lost, texts, frozenset({"b" * 64}), departed)
        self.assertEqual(
            refresh.removed_index_identities(index, rows, lost, texts, frozenset(texts), departed),
            {self.padding},
        )
        with self.assertRaisesRegex(refresh.RefreshError, "not have it in the notice population"):
            refresh.removed_index_identities(
                index, rows, lost, texts, frozenset({"b" * 64}), frozenset({self.pdf})
            )

    def test_partially_named_in_closure_removals_refuse(self):
        old, new = self.graphs(padding_in_closure=True)
        old[self.digest]["deps"].append({"pkg": self.pdf, "dep_kinds": [{"kind": None}]})
        with self.assertRaisesRegex(refresh.RefreshError, "--admit-closure-removal"):
            refresh.require_explained_notice_closure(
                old, new, ["app"], removed=frozenset({self.pdf, self.padding}),
                admitted_removals=frozenset({self.padding}),
            )

    def test_registry_crate_resourced_into_the_workspace_is_not_a_removal(self):
        before = [package("digest", source=SOURCE), self.removed()]
        after = [before[0]]
        self.assertEqual(
            refresh.split_registry_removals(before, after, frozenset({"app", "pdf"})),
            (before, []),
        )

    def index(self):
        text = lambda key: {"sha256": key * 64, "bytes": 1, "source": {}}
        return {
            "packages": [
                {"identity": self.digest, "windows_notice_population": True,
                 "notice_references": [text("a")]},
                {"identity": self.padding, "windows_notice_population": True,
                 "notice_references": [text("a"), text("b")]},
                {"identity": self.pdf, "windows_notice_population": False,
                 "notice_references": [text("c")]},
            ],
            "path_dependencies": [
                {"identity": "shim@1.0.0 (path+vendor/shim)", "windows_notice_population": True,
                 "notice_references": [text("b")]},
            ],
        }

    def test_removal_keeping_every_notice_text_referenced_is_admitted(self):
        rows = [self.removed("padding"), self.removed()]
        self.assertEqual(
            refresh.removed_index_identities(
                self.index(), rows, frozenset({self.padding}), {"a" * 64, "b" * 64}
            ),
            {self.padding, self.pdf},
        )

    def test_removal_orphaning_a_notice_text_refuses(self):
        index = self.index()
        index["path_dependencies"] = []
        with self.assertRaisesRegex(refresh.RefreshError, "referenced by no"):
            refresh.removed_index_identities(
                index, [self.removed("padding")], frozenset({self.padding}), {"a" * 64, "b" * 64}
            )

    def test_named_orphaned_notice_text_may_leave_and_only_by_name(self):
        index = self.index()
        index["path_dependencies"] = []
        texts = {"a" * 64, "b" * 64}
        row = [self.removed("padding")]
        lost = frozenset({self.padding})
        self.assertEqual(
            refresh.removed_index_identities(index, row, lost, texts, frozenset({"b" * 64})),
            {self.padding},
        )
        with self.assertRaisesRegex(refresh.RefreshError, "not orphaned"):
            refresh.removed_index_identities(
                index, row, lost, texts, frozenset({"a" * 64, "b" * 64})
            )
        index["path_dependencies"] = self.index()["path_dependencies"]
        with self.assertRaisesRegex(refresh.RefreshError, "not orphaned"):
            refresh.removed_index_identities(index, row, lost, texts, frozenset({"b" * 64}))

    def test_text_removal_operand_must_be_a_digest(self):
        self.assertEqual(refresh.parse_text_removals(["b" * 64]), frozenset({"b" * 64}))
        with self.assertRaises(SystemExit):
            refresh.parse_text_removals(["B" * 64])

    def test_population_flag_must_match_the_recovered_closure(self):
        with self.assertRaisesRegex(refresh.RefreshError, "population flag"):
            refresh.removed_index_identities(
                self.index(), [self.removed("padding")], frozenset(), {"a" * 64, "b" * 64}
            )

    def prior(self, scratch, payload):
        import io
        import json
        import tarfile

        archive = Path(scratch) / "prior.tar.gz"
        data = json.dumps(payload).encode()
        with tarfile.open(archive, "w:gz") as tar:
            info = tarfile.TarInfo(refresh.GRAPH_MEMBER_NAME)
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))
        return archive

    def metadata(self, scratch, features):
        import json

        path = Path(scratch) / "metadata.json"
        path.write_text(json.dumps({
            "packages": [{"id": "app-id", "name": "app", "version": "1.0.0", "source": None}],
            "resolve": {"nodes": [{"id": "app-id", "deps": [], "features": features}]},
        }))
        return path

    def test_unwrapped_embedded_graph_must_match_prior_metadata(self):
        bare = {"workspace:app": {"features": [], "deps": []}}
        with tempfile.TemporaryDirectory() as scratch:
            archive = self.prior(scratch, bare)
            with self.assertRaisesRegex(refresh.RefreshError, "--prior-metadata"):
                refresh.load_prior_graph(archive, None)
            self.assertEqual(
                refresh.load_prior_graph(archive, self.metadata(scratch, [])), bare
            )
            with self.assertRaisesRegex(refresh.RefreshError, "does not reproduce"):
                refresh.load_prior_graph(archive, self.metadata(scratch, ["std"]))
            wrapped = self.prior(scratch, {"graph": bare})
            self.assertEqual(refresh.load_prior_graph(wrapped, None), bare)


class RegistryUpgrade(unittest.TestCase):
    def crate(self, version="1.0.1", expression="MIT", text=b"same licence\n", extra=None):
        files = {"Cargo.toml": f'[package]\nname="digest"\nversion="{version}"\nlicense="{expression}"\n'.encode(),
                 "LICENSE": text, "src/lib.rs": version.encode(), **(extra or {})}
        files = {name: data for name, data in files.items() if data is not None}
        stream = io.BytesIO()
        with tarfile.open(fileobj=stream, mode="w:gz") as archive:
            for name, data in files.items():
                member = tarfile.TarInfo(f"digest-{version}/{name}")
                member.size = len(data)
                archive.addfile(member, io.BytesIO(data))
        return stream.getvalue(), files

    def row(self, version="1.0.0", checksum="a" * 64):
        return {**package("digest", version, SOURCE), "checksum": checksum}

    def test_pairs_only_unambiguous_checksummed_crates_io_upgrades(self):
        old, new = self.row(), self.row("1.0.1")
        self.assertEqual(refresh.split_registry_upgrades([old], [new]), [(old, new)])
        # An added crate name nothing removed is an addition, left unpaired,
        # including a new version beside a surviving older one.
        kept = {**self.row("0.5.0"), "name": "kept"}
        beside = {**kept, "version": "0.6.0"}
        self.assertEqual(refresh.split_registry_upgrades([old], [new, {**new, "name": "added"}]), [(old, new)])
        self.assertEqual(refresh.split_registry_upgrades([old, kept], [new, kept, beside]), [(old, new)])
        for left, right in (
            ([old], [{**new, "checksum": "invalid"}]),
            ([old], [{**new, "source": "git+https://example.invalid/repo"}]),
            ([old], [{**new, "source": "registry+https://example.invalid/index"}]),
            ([old], [self.row("0.9.0")]),
            ([old], [self.row("1.0.1-rc.1")]),
            # An added version of an upgraded crate is ambiguous, not an addition.
            ([old], [new, self.row("1.0.2")]),
            # A removal still cannot ride with an upgrade, additions or not.
            ([old, {**old, "name": "gone"}], [new, {**new, "name": "added"}]),
            ([old, self.row("0.5.0")], [new]),
            ([old, old], [new]),
        ):
            with self.subTest(left=left, right=right), self.assertRaises(refresh.RefreshError):
                refresh.split_registry_upgrades(left, right)

    def test_upgraded_identity_cannot_promote_or_remove_a_closure_member(self):
        old, new = "digest@1.0.0", "digest@1.0.1"
        before = {"workspace:app": {"deps": [{"pkg": old, "dep_kinds": [{"kind": None}]}]}, old: {"deps": []}}
        after = {"workspace:app": {"deps": [{"pkg": new, "dep_kinds": [{"kind": None}]}]}, new: {"deps": []}}
        mapped = refresh.replace_graph_identities(after, {new: old})
        self.assertEqual(refresh.require_explained_notice_closure(before, mapped, ["app"]), frozenset())
        for left, right in ((before, {**mapped, "workspace:app": {"deps": []}}),
                            ({**before, "workspace:app": {"deps": []}}, mapped)):
            with self.assertRaises(refresh.RefreshError):
                refresh.require_explained_notice_closure(left, right, ["app"])

    def fixture(self, root, expression="MIT", new_expression=None, new_text=b"same licence\n", extra=None, git_move=False, old_header=None, old_extra=None,
                addition=None, addition_version="1.0.0", addition_licence="MIT", drop_outside=False):
        """`addition` names a registry crate the new lock adds beside the
        upgrade (vendored under `new-vendor/`); `inside` puts it in the closure
        as a new dependency of the upgraded crate, the zip 9.9.0 shape."""
        data, files = self.crate(expression=new_expression or expression, text=new_text, extra=extra)
        old_data, old_files = self.crate("1.0.0", expression, extra={**({"src/lib.rs": old_header + b"fn old() {}\n"} if old_header else {}), **(old_extra or {})})
        old, new = self.row(checksum=refresh.sha256_bytes(old_data)), self.row("1.0.1", refresh.sha256_bytes(data))
        outside = {**package("outside", source=SOURCE), "checksum": "b" * 64}
        git_old = package("transport", source="git+https://example.invalid/transport#" + "a" * 40)
        git_new = {**git_old, "source": git_old["source"].replace("a" * 40, "b" * 40)}
        added = None
        if addition:
            name = "digest" if addition == "colliding" else "extra"
            added_files = {"Cargo.toml": f'[package]\nname="{name}"\nversion="{addition_version}"\nlicense="{addition_licence}"\n'.encode(),
                           "LICENSE": b"added licence\n", "lib.rs": b"added source"}
            directory = root / "new-vendor" / f"{name}-{addition_version}"
            directory.mkdir(parents=True)
            for member, content in added_files.items():
                (directory / member).write_bytes(content)
            checksum = refresh.sha256_bytes(b"added-archive")
            (directory / ".cargo-checksum.json").write_text(json.dumps(
                {"package": checksum, "files": {m: refresh.sha256_bytes(b) for m, b in added_files.items()}}))
            added = {**package(name, addition_version, SOURCE), "checksum": checksum}
        def external(row):
            rows = [row] + ([] if drop_outside and row == new else [outside])
            rows += [git_old if row == old else git_new] if git_move else []
            return rows + ([added] if added and row == new else [])
        def lock(row):
            def edges(p):
                return 'dependencies=["extra"]\n' if p is new and addition == "inside" else ""
            return ('version=4\n[[package]]\nname="app"\nversion="1.0.0"\ndependencies=["digest"]\n'
                    + ''.join(f'[[package]]\nname="{p["name"]}"\nversion="{p["version"]}"\nsource="{p["source"]}"\nchecksum="{p["checksum"]}"\n{edges(p)}' for p in external(row))).encode()
        def metadata(row):
            edge = lambda key: {"name": key, "pkg": key, "dep_kinds": [{"kind": None}]}
            later = added is not None and row == new
            return {"packages": [{**package("app"), "id": "app", "source": None},
                                 {**row, "id": "digest"}, {**outside, "id": "outside"}]
                                + ([{**added, "id": "added"}] if later else []),
                    "resolve": {"nodes": [
                        {"id": "app", "features": [], "deps": [edge("digest")]},
                        {"id": "digest", "features": [], "deps": [edge("added")] if later and addition == "inside" else []},
                        {"id": "outside", "features": [], "deps": []}]
                        + ([{"id": "added", "features": [], "deps": []}] if later else [])}}
        old_meta, new_meta = metadata(old), metadata(new)
        distribution = root / "core/distribution"
        distribution.mkdir(parents=True)
        (root / "core/Cargo.toml").write_text('[workspace]\nmembers=[]\n')
        (distribution / "shipped-core-features.txt").write_text("")
        (distribution / "inventory.toml").write_text('[[entry]]\nkind="bin"\npackage="app"\ntargets=["windows-x86_64"]\n')
        (root / refresh.LOCK_RELATIVE_PATH).write_bytes(lock(new))
        vendor = root / "vendor"
        for row, source_files in [(old, old_files), (outside, {"Cargo.toml": b'[package]\nname="outside"\nversion="1.0.0"\n', "lib.rs": b"unchanged source"})]:
            directory = vendor / f'{row["name"]}-{row["version"]}'
            directory.mkdir(parents=True)
            for name, content in source_files.items():
                p = directory / name
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_bytes(content)
            (directory / ".cargo-checksum.json").write_text(json.dumps({"package": row["checksum"], "files": {n: refresh.sha256_bytes(b) for n, b in source_files.items()}}))
        rows, members, texts = refresh.added_package_rows([old], {(old["name"], old["version"]): {"license": expression}}, vendor, frozenset({("digest", "1.0.0")}))
        for member, content in (old_extra or {}).items():
            if Path(member).name.startswith("LICENSE"):
                digest = refresh.sha256_bytes(content)
                rows[0]["notice_references"].append({
                    "bytes": len(content), "sha256": digest,
                    "source": {"archive_sha256": old["checksum"], "kind": "cargo-registry-archive",
                               "member": member, "source_url": "https://static.crates.io/crates/digest/digest-1.0.0.crate"},
                })
                texts[digest] = content
        if old_header:
            digest = refresh.sha256_bytes(old_header)
            rows[0]["notice_references"].append({
                "byte_start_inclusive": 0, "byte_end_exclusive": len(old_header), "bytes": len(old_header), "sha256": digest,
                "source": {"archive_sha256": old["checksum"], "kind": "cargo-registry-archive", "member": "src/lib.rs",
                           "source_url": "https://static.crates.io/crates/digest/digest-1.0.0.crate"},
                "source_sha256": refresh.sha256_bytes(old_files["src/lib.rs"]),
            })
            texts[digest] = old_header
        notices, spans = refresh.render_notices(texts)
        (root / refresh.NOTICES_RELATIVE_PATH).write_bytes(notices)
        archive = root / "prior.tar.gz"
        archive_members = {"Cargo.lock": lock(old), refresh.GRAPH_MEMBER_NAME: json.dumps({"graph": refresh.normalize_graph(old_meta)}).encode(), **members}
        for p in (vendor / "outside-1.0.0").iterdir():
            archive_members[f"vendor/outside-1.0.0/{p.name}"] = p.read_bytes()
        with tarfile.open(archive, "w:gz") as tar:
            for name, content in archive_members.items():
                member = tarfile.TarInfo(name)
                member.size = len(content)
                tar.addfile(member, io.BytesIO(content))
        index = {"packages": rows + [{**outside, "identity": f'outside@1.0.0 ({SOURCE})', "windows_notice_population": False}],
                 "notices_sha256": refresh.sha256_bytes(notices), "notice_texts": spans,
                 "cargo_lock_sha256": refresh.sha256_bytes(lock(old)),
                 "population": {"source_sha256": refresh.external_population_sha256(external(old)), "source_package_count": len(external(old)), "windows_notice_package_count": 1},
                 "dependency_source_companion": {"filename": archive.name, "bytes": archive.stat().st_size, "sha256": refresh.sha256_file(archive)}}
        (root / refresh.INDEX_RELATIVE_PATH).write_text(json.dumps(index))
        return archive, new_meta, data, archive_members

    def run_refresh(self, root, archive, metadata, data, vendor=None, **kwargs):
        original = refresh.upgraded_package_rows
        fetches = []
        def fetch(url):
            fetches.append(url)
            return 200, data
        with patch.object(refresh, "query_cargo_metadata", return_value=metadata), \
             patch.object(refresh, "run_cargo_vendor", side_effect=AssertionError("full vendor forbidden")), \
             patch.object(refresh, "upgraded_package_rows", side_effect=lambda *args, **kw: original(*args, fetch=fetch, **kw)):
            result = refresh.refresh(root, archive, None, root / "out", vendor, **kwargs)
        self.assertEqual(len(fetches), 1)
        return result

    def test_incremental_refresh_keeps_surviving_members_and_notices_identical(self):
        for expression in ("MIT", "CDLA-Permissive-2.0",
                           "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT"):
            with self.subTest(expression=expression), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, data, prior = self.fixture(root, expression)
                before = (root / refresh.NOTICES_RELATIVE_PATH).read_bytes()
                result = self.run_refresh(root, archive, metadata, data)
                self.assertIsNone(result["new_notices"])
                self.assertEqual(result["new_index"]["notices_sha256"], refresh.sha256_bytes(before))
                self.assertEqual(result["new_index"]["packages"][0]["version"], "1.0.1")
                self.assertEqual(result["new_index"]["packages"][0]["license_expression"], expression)
                with tarfile.open(root / "out" / result["report"]["new_archive"]["filename"]) as tar:
                    observed = {m.name: tar.extractfile(m).read() for m in tar if m.isfile()}
                survivors = {n: b for n, b in prior.items() if n.startswith("vendor/outside-")}
                self.assertTrue(survivors)
                self.assertEqual({n: observed[n] for n in survivors}, survivors)
                self.assertFalse(any(n.startswith("vendor/digest-1.0.0/") for n in observed))
                self.assertIn("vendor/digest-1.0.1/.cargo-checksum.json", observed)

    def test_an_unchanged_source_header_carries_across_the_upgrade(self):
        header = b"// Copyright the authors\n\n"
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, metadata, data, _ = self.fixture(root, old_header=header, extra={"src/lib.rs": header + b"fn new() {}\n"})
            before = (root / refresh.NOTICES_RELATIVE_PATH).read_bytes()
            result = self.run_refresh(root, archive, metadata, data)
            self.assertIsNone(result["new_notices"])
            self.assertEqual(result["new_index"]["notices_sha256"], refresh.sha256_bytes(before))
            row = result["new_index"]["packages"][0]
            carried = [ref for ref in row["notice_references"] if "byte_end_exclusive" in ref]
            self.assertEqual([ref["sha256"] for ref in carried], [refresh.sha256_bytes(header)])
            self.assertEqual(carried[0]["source"]["archive_sha256"], row["archive_sha256"])
            self.assertIn("digest-1.0.1.crate", carried[0]["source"]["source_url"])
            self.assertEqual(carried[0]["source_sha256"], refresh.sha256_bytes(header + b"fn new() {}\n"))

    def test_a_moved_header_or_copyright_statement_refuses(self):
        header = b"// Copyright the authors\n\n"
        for extra, message in (
            ({"src/lib.rs": b"// Copyright others\n\n" + b"fn new() {}\n"}, "copyright statements changed"),
            ({"src/lib.rs": header + b"fn new() {}\n", "src/new.rs": b"// Copyright others\n"}, "copyright statements changed"),
            ({"src/lib.rs": b"// Copyright the authors\nfn new() {}\n"}, "source header changed"),
        ):
            with self.subTest(extra=extra), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, data, _ = self.fixture(root, old_header=header, extra=extra)
                with self.assertRaisesRegex(refresh.RefreshError, message):
                    self.run_refresh(root, archive, metadata, data)

    def test_licence_and_acquisition_refusals_leave_published_inputs_untouched(self):
        for changes in ({"new_expression": "ISC"}, {"new_text": b"changed\n"},
                        {"expression": "GPL-3.0-only"}, {"expression": "unknown"},
                        {"expression": "Apache-2.0 WITH unknown-exception"},
                        {"expression": "GPL-3.0-only WITH LLVM-exception"},
                        {"expression": "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT",
                         "new_expression": "Apache-2.0 OR MIT"},
                        {"expression": "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT",
                         "new_text": b"changed\n"},
                        {"extra": {"native/NOTICE": b"new terms"}},
                        {"extra": {"Cargo.toml": b'[package]\nname="digest"\nversion="1.0.1"\nlicense="MIT"\nlicense-file="missing"\n'}}):
            with self.subTest(changes=changes), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, data, _ = self.fixture(root, **changes)
                paths = [root / refresh.INDEX_RELATIVE_PATH, root / refresh.NOTICES_RELATIVE_PATH]
                before = [p.read_bytes() for p in paths]
                with self.assertRaises(refresh.RefreshError):
                    self.run_refresh(root, archive, metadata, data)
                self.assertEqual([p.read_bytes() for p in paths], before)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, metadata, data, _ = self.fixture(root)
            with self.assertRaisesRegex(refresh.RefreshError, "checksum"):
                self.run_refresh(root, archive, metadata, data + b"corrupt")

    def test_sequential_verifier_still_rejects_corrupt_surviving_sources(self):
        for corruption in ("source", "missing-null-checksum"):
            with self.subTest(corruption=corruption), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, data, members = self.fixture(root)
                if corruption == "source":
                    members["vendor/outside-1.0.0/lib.rs"] = b"corrupt source"
                else:
                    name = "vendor/outside-1.0.0/.cargo-checksum.json"
                    checks = json.loads(members[name])
                    checks["files"]["missing.rs"] = None
                    members[name] = json.dumps(checks).encode()
                with tarfile.open(archive, "w:gz") as tar:
                    for name, content in members.items():
                        member = tarfile.TarInfo(name)
                        member.size = len(content)
                        tar.addfile(member, io.BytesIO(content))
                path = root / refresh.INDEX_RELATIVE_PATH
                index = json.loads(path.read_text())
                index["dependency_source_companion"].update(bytes=archive.stat().st_size, sha256=refresh.sha256_file(archive))
                path.write_text(json.dumps(index))
                with self.assertRaisesRegex(refresh.RefreshError, "failed its checksum"):
                    self.run_refresh(root, archive, metadata, data)

    def test_upgrades_cannot_mix_a_git_pin_move_or_closure_review(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, metadata, data, _ = self.fixture(root)
            with self.assertRaisesRegex(refresh.RefreshError, "cannot mix"):
                self.run_refresh(root, archive, metadata, data, promotions=frozenset({("outside", "1.0.0")}))
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, metadata, data, _ = self.fixture(root, git_move=True)
            with self.assertRaisesRegex(refresh.RefreshError, "cannot mix git moves"):
                self.run_refresh(root, archive, metadata, data)

    def test_upgrade_rides_with_an_addition_outside_the_closure(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, metadata, data, prior = self.fixture(root, addition="outside")
            before = (root / refresh.NOTICES_RELATIVE_PATH).read_bytes()
            result = self.run_refresh(root, archive, metadata, data, root / "new-vendor")
            index, report = result["new_index"], result["report"]
            self.assertIsNone(result["new_notices"])
            self.assertEqual(index["notices_sha256"], refresh.sha256_bytes(before))
            population = {(row["name"], row["version"]): row["windows_notice_population"] for row in index["packages"]}
            self.assertEqual(population, {("digest", "1.0.1"): True, ("extra", "1.0.0"): False, ("outside", "1.0.0"): False})
            self.assertEqual(index["population"]["source_package_count"], 3)
            self.assertEqual(index["population"]["windows_notice_package_count"], 1)
            self.assertEqual([row["to"] for row in report["licence_identical_registry_upgrades"]], [f"digest@1.0.1 ({SOURCE})"])
            self.assertEqual([row["identity"] for row in report["added_packages_outside_windows_notice_closure"]], [f"extra@1.0.0 ({SOURCE})"])
            self.assertEqual(report["added_notice_texts"], [])
            with tarfile.open(root / "out" / index["dependency_source_companion"]["filename"]) as tar:
                observed = {m.name: tar.extractfile(m).read() for m in tar if m.isfile()}
            self.assertEqual({n: observed[n] for n in prior if n.startswith("vendor/outside-")},
                             {n: b for n, b in prior.items() if n.startswith("vendor/outside-")})
            self.assertFalse(any(n.startswith("vendor/digest-1.0.0/") for n in observed))
            self.assertIn("vendor/digest-1.0.1/.cargo-checksum.json", observed)
            self.assertEqual(observed["vendor/extra-1.0.0/LICENSE"], b"added licence\n")

    def test_upgrade_rides_with_a_named_addition_inside_the_closure(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, metadata, data, _ = self.fixture(root, addition="inside")
            result = self.run_refresh(root, archive, metadata, data, root / "new-vendor",
                                      admissions=frozenset({("extra", "1.0.0")}))
            index, report = result["new_index"], result["report"]
            same, added = b"same licence\n", b"added licence\n"
            # Exactly what the addition path renders: the upgraded package's
            # text unchanged, plus the named addition's, and nothing else.
            expected, spans = refresh.render_notices({refresh.sha256_bytes(t): t for t in (same, added)})
            self.assertEqual(result["new_notices"], expected)
            self.assertEqual(index["notice_texts"], spans)
            self.assertEqual(index["notices_sha256"], refresh.sha256_bytes(expected))
            self.assertEqual(report["added_notice_texts"], [refresh.sha256_bytes(added)])
            self.assertEqual(report["removed_notice_texts"], [])
            population = {(row["name"], row["version"]): row["windows_notice_population"] for row in index["packages"]}
            self.assertEqual(population, {("digest", "1.0.1"): True, ("extra", "1.0.0"): True, ("outside", "1.0.0"): False})
            self.assertEqual(index["population"]["windows_notice_package_count"], 2)
            digest = next(row for row in index["packages"] if row["name"] == "digest")
            self.assertEqual([ref["sha256"] for ref in digest["notice_references"]], [refresh.sha256_bytes(same)])

    def test_upgrade_with_additions_refusals(self):
        named = frozenset({("extra", "1.0.0")})
        cases = (
            # An added version of the upgraded crate is ambiguous, not an addition.
            ({"addition": "colliding", "addition_version": "1.0.2"}, {}, "ambiguous"),
            ({"addition": "colliding", "addition_version": "0.9.0"}, {}, "ambiguous"),
            # A removal still refuses beside an upgrade, named or not.
            ({"drop_outside": True}, {}, "cannot mix removals"),
            ({"addition": "outside", "drop_outside": True}, {}, "cannot mix removals"),
            ({"addition": "inside", "drop_outside": True},
             {"admissions": named, "removals": frozenset({("outside", "1.0.0")})}, "cannot mix removals"),
            # The addition half keeps every addition check.
            ({"addition": "inside"}, {}, "--admit-closure-addition"),
            ({"addition": "outside"}, {"admissions": named}, "do not reach"),
            ({"addition": "outside", "addition_licence": "GPL-3.0-only"}, {}, "permissive"),
            ({"addition": "inside"}, {"admissions": named, "promotions": frozenset({("outside", "1.0.0")})}, "cannot mix"),
            # And the upgrade half every upgrade check.
            ({"addition": "outside", "new_text": b"changed\n"}, {}, "licence/notice texts changed"),
        )
        for fixture, kwargs, message in cases:
            with self.subTest(fixture=fixture, kwargs=kwargs), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, data, _ = self.fixture(root, **fixture)
                paths = [root / refresh.INDEX_RELATIVE_PATH, root / refresh.NOTICES_RELATIVE_PATH]
                before = [p.read_bytes() for p in paths]
                with self.assertRaisesRegex(refresh.RefreshError, message):
                    self.run_refresh(root, archive, metadata, data, root / "new-vendor", **kwargs)
                self.assertEqual([p.read_bytes() for p in paths], before)

    def test_named_licence_election_outside_the_closure(self):
        expression = "CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception"
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, metadata, data, _ = self.fixture(root, addition="outside", addition_licence=expression)
            before = (root / refresh.NOTICES_RELATIVE_PATH).read_bytes()
            result = self.run_refresh(root, archive, metadata, data, root / "new-vendor",
                                      licence_elections=frozenset({("extra", "1.0.0")}))
            index, report = result["new_index"], result["report"]
            self.assertIsNone(result["new_notices"])
            self.assertEqual(index["notices_sha256"], refresh.sha256_bytes(before))
            row = next(row for row in index["packages"] if row["name"] == "extra")
            self.assertFalse(row["windows_notice_population"])
            self.assertEqual(row["license_expression"], expression)
            self.assertEqual(report["licence_elections"], [{
                "identity": f"extra@1.0.0 ({SOURCE})", "license_expression": expression, "elected": "CC0-1.0",
            }])
            self.assertEqual(report["added_notice_texts"], [])

    def test_licence_election_refusals(self):
        named = frozenset({("extra", "1.0.0")})
        expression = "CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception"
        cases = (
            ({"addition": "outside", "addition_licence": expression}, {}, "permissive"),
            ({"addition": "outside", "addition_licence": expression},
             {"licence_elections": frozenset({("other", "1.0.0")})}, "licence election .* not registry"),
            ({"addition": "outside", "addition_licence": "MIT"}, {"licence_elections": named}, "wholly permissive"),
            ({"addition": "inside", "addition_licence": expression},
             {"admissions": named, "licence_elections": named}, "once"),
            ({"addition": "inside", "addition_licence": expression},
             {"licence_elections": named}, "--admit-closure-addition"),
            ({"addition": "outside", "addition_licence": "Apache-2.0 WITH LLVM-exception OR GPL-2.0-only"},
             {"licence_elections": named}, "permissive"),
        )
        for fixture, kwargs, message in cases:
            with self.subTest(fixture=fixture, kwargs=kwargs), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, data, _ = self.fixture(root, **fixture)
                paths = [root / refresh.INDEX_RELATIVE_PATH, root / refresh.NOTICES_RELATIVE_PATH]
                before = [p.read_bytes() for p in paths]
                with self.assertRaisesRegex(refresh.RefreshError, message):
                    self.run_refresh(root, archive, metadata, data, root / "new-vendor", **kwargs)
                self.assertEqual([p.read_bytes() for p in paths], before)

    def removal_fixture(self, root, **kwargs):
        return self.fixture(
            root, old_header=b"// Copyright native authors\n\n",
            old_extra={"native/LICENSE": b"native redistribution terms\n", **kwargs.pop("old_extra", {})},
            extra={"src/lib.rs": None, **kwargs.pop("extra", {})}, **kwargs,
        )

    def source_removals(self):
        return frozenset(("digest", "1.0.1", name) for name in ("src/lib.rs", "native/LICENSE"))

    def test_reviewed_removed_sources_drop_only_orphaned_texts(self):
        for shared in (False, True):
            with self.subTest(shared=shared), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, data, _ = self.removal_fixture(root)
                path = root / refresh.INDEX_RELATIVE_PATH
                index = json.loads(path.read_text())
                native = next(ref for ref in index["packages"][0]["notice_references"]
                              if ref["source"]["member"] == "native/LICENSE")
                if shared:
                    index["path_dependencies"] = [{"name": "shared", "identity": "shared@1.0.0",
                        "windows_notice_population": True, "notice_references": [
                            {**native, "source": {"kind": "shipped-license", "path": "shared/LICENSE"}}
                        ]}]
                    path.write_text(json.dumps(index))
                result = self.run_refresh(root, archive, metadata, data,
                                          notice_source_removals=self.source_removals())
                row = next(row for row in result["new_index"]["packages"] if row["name"] == "digest")
                self.assertEqual([ref["source"]["member"] for ref in row["notice_references"]], ["LICENSE"])
                self.assertEqual(row["notice_references"][0]["source"]["archive_sha256"], row["archive_sha256"])
                expected = {refresh.sha256_bytes(b"same licence\n")}
                if shared:
                    expected.add(native["sha256"])
                self.assertEqual({row["sha256"] for row in result["new_index"]["notice_texts"]}, expected)
                self.assertEqual(set(result["report"]["removed_notice_texts"]),
                                 {row["sha256"] for row in index["notice_texts"]} - expected)
                self.assertEqual(result["report"]["licence_identical_registry_upgrades"], [])

    def test_removed_source_admission_refuses_stale_retained_or_relocated_material(self):
        for extra, admissions, message in (
            ({}, frozenset(), "licence/notice texts changed"),
            ({}, self.source_removals() | {("digest", "1.0.0", "missing")}, "new version"),
            ({}, self.source_removals() | {("digest", "1.0.1", "missing")}, "indexed and absent"),
            ({"src/lib.rs": b"retained"}, self.source_removals(), "indexed and absent"),
            ({"renamed.c": b"// Copyright native authors\n\n"}, self.source_removals(), "survives"),
            ({"native/NOTICE": b"new terms"}, self.source_removals(), "licence/notice texts changed"),
            ({"new.rs": b"// Copyright new author\n"}, self.source_removals(), "copyright statements changed"),
        ):
            with self.subTest(extra=extra, admissions=admissions), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, data, _ = self.removal_fixture(root, extra=extra)
                with self.assertRaisesRegex(refresh.RefreshError, message):
                    self.run_refresh(root, archive, metadata, data, notice_source_removals=admissions)

    def test_removed_sources_do_not_bypass_retained_licence_or_prior_span_checks(self):
        for change in ("licence", "span", "checksum"):
            with self.subTest(change=change), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, data, _ = self.removal_fixture(
                    root, **({"new_text": b"changed terms"} if change == "licence" else {}))
                if change == "span":
                    path = root / refresh.INDEX_RELATIVE_PATH
                    index = json.loads(path.read_text())
                    ref = next(ref for ref in index["packages"][0]["notice_references"]
                               if "byte_end_exclusive" in ref)
                    ref["byte_start_inclusive"] += 1
                    path.write_text(json.dumps(index))
                if change == "checksum":
                    data += b"corrupt"
                with self.assertRaises(refresh.RefreshError):
                    self.run_refresh(root, archive, metadata, data, notice_source_removals=self.source_removals())

    def test_source_review_still_checks_retained_headers_and_copyrights(self):
        header = b"// Copyright retained authors\n// retained terms\n\n"
        for changed in (header, b"// Copyright other authors\n", header.replace(b"retained terms", b"modified terms")):
            with self.subTest(changed=changed), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                old_source = header + b"fn old() {}\n"
                archive, metadata, data, _ = self.removal_fixture(
                    root, old_extra={"kept.rs": old_source}, extra={"kept.rs": changed + b"fn new() {}\n"})
                path = root / refresh.INDEX_RELATIVE_PATH
                index = json.loads(path.read_text())
                index["packages"][0]["notice_references"].append({
                    "bytes": len(header), "sha256": refresh.sha256_bytes(header),
                    "byte_start_inclusive": 0, "byte_end_exclusive": len(header),
                    "source_sha256": refresh.sha256_bytes(old_source),
                    "source": {"kind": "cargo-registry-archive", "member": "kept.rs",
                               "archive_sha256": index["packages"][0]["archive_sha256"]},
                })
                notices_path = root / refresh.NOTICES_RELATIVE_PATH
                old_notices = notices_path.read_bytes()
                texts = {row["sha256"]: old_notices[row["byte_start_inclusive"]:row["byte_end_exclusive"]]
                         for row in index["notice_texts"]}
                texts[refresh.sha256_bytes(header)] = header
                notices, index["notice_texts"] = refresh.render_notices(texts)
                index["notices_sha256"] = refresh.sha256_bytes(notices)
                notices_path.write_bytes(notices)
                path.write_text(json.dumps(index))
                if changed == header:
                    self.run_refresh(root, archive, metadata, data, notice_source_removals=self.source_removals())
                else:
                    with self.assertRaisesRegex(refresh.RefreshError, "copyright statements changed|source header changed"):
                        self.run_refresh(root, archive, metadata, data, notice_source_removals=self.source_removals())

    def test_removed_source_cli_publishes_only_after_verification(self):
        original = refresh.upgraded_package_rows
        for corrupt in (False, True):
            with self.subTest(corrupt=corrupt), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, data, _ = self.removal_fixture(root)
                paths = [root / refresh.INDEX_RELATIVE_PATH, root / refresh.NOTICES_RELATIVE_PATH]
                before = [path.read_bytes() for path in paths]
                def fetch(_url):
                    return 200, data + (b"corrupt" if corrupt else b"")
                args = ["--repo", str(root), "--prior-archive", str(archive), "--out", str(root / "out")]
                for name, version, member in self.source_removals():
                    args += ["--admit-removed-notice-source", f"{name}@{version}:{member}"]
                with patch.object(refresh, "query_cargo_metadata", return_value=metadata), \
                     patch.object(refresh, "upgraded_package_rows", side_effect=lambda *a, **kw: original(*a, fetch=fetch, **kw)), \
                     patch("sys.stdout", new=io.StringIO()), patch("sys.stderr", new=io.StringIO()):
                    code = refresh.main(args)
                self.assertEqual(code, 1 if corrupt else 0)
                after = [path.read_bytes() for path in paths]
                if corrupt:
                    self.assertEqual(after, before)
                else:
                    self.assertTrue(all(a != b for a, b in zip(after, before)))

    def test_archive_duplicate_paths_links_and_traversal_refuse(self):
        for name, kind in (("digest-1.0.1/../escaped", tarfile.REGTYPE),
                           ("digest-1.0.1/link", tarfile.SYMTYPE),
                           ("digest-1.0.1/Cargo.toml", tarfile.REGTYPE)):
            with self.subTest(name=name, kind=kind), tempfile.TemporaryDirectory() as tmp:
                stream = io.BytesIO()
                with tarfile.open(fileobj=stream, mode="w:gz") as tar:
                    for entry in ["digest-1.0.1/Cargo.toml", name]:
                        member = tarfile.TarInfo(entry)
                        member.type = kind if entry == name else tarfile.REGTYPE
                        tar.addfile(member, io.BytesIO(b""))
                data = stream.getvalue()
                with self.assertRaises(refresh.RefreshError):
                    refresh.acquire_registry_upgrade(self.row("1.0.1", refresh.sha256_bytes(data)), Path(tmp), lambda _: (200, data))


class ReviewedMixedMove(unittest.TestCase):
    """One dependency family replacing another: named in-closure additions ride
    with named in-closure removals, and a survivor the removal takes out of
    Windows reach leaves the population by name (the chrono -> jiff shape)."""

    def crate_files(self, name, text):
        return {"Cargo.toml": f'[package]\nname="{name}"\nversion="1.0.0"\nlicense="MIT"\n'.encode(),
                "LICENSE": text, "lib.rs": name.encode()}

    def write_vendor(self, vendor, name, files):
        directory = vendor / f"{name}-1.0.0"
        directory.mkdir(parents=True)
        for member, content in files.items():
            (directory / member).write_bytes(content)
        checksum = refresh.sha256_bytes(name.encode() + b"-archive")
        (directory / ".cargo-checksum.json").write_text(json.dumps(
            {"package": checksum, "files": {m: refresh.sha256_bytes(b) for m, b in files.items()}}))
        return {**package(name, source=SOURCE), "checksum": checksum}

    def fixture(self, root):
        texts = {name: f"{name} licence\n".encode() for name in ("digest", "oldtz", "clock", "holder", "newtz")}
        prior_vendor, new_vendor = root / "prior-vendor", root / "new-vendor"
        rows = {name: self.write_vendor(prior_vendor, name, self.crate_files(name, texts[name]))
                for name in ("digest", "oldtz", "clock", "holder")}
        rows["newtz"] = self.write_vendor(new_vendor, "newtz", self.crate_files("newtz", texts["newtz"]))
        deps = {"old": {"app": ["digest", "oldtz"], "oldtz": ["clock"], "holder": ["clock"]},
                "new": {"app": ["digest", "newtz"], "holder": ["clock"]}}
        names = {"old": ["digest", "oldtz", "clock", "holder"], "new": ["digest", "clock", "holder", "newtz"]}
        def lock(state):
            body = 'version=4\n[[package]]\nname="app"\nversion="1.0.0"\ndependencies=' + json.dumps(deps[state]["app"]) + "\n"
            for name in names[state]:
                r = rows[name]
                body += f'[[package]]\nname="{name}"\nversion="1.0.0"\nsource="{SOURCE}"\nchecksum="{r["checksum"]}"\n'
                if name in deps[state]:
                    body += "dependencies=" + json.dumps(deps[state][name]) + "\n"
            return body.encode()
        def metadata(state):
            edge = lambda name: {"name": name, "pkg": name, "dep_kinds": [{"kind": None}]}
            packages = [{"id": "app", "name": "app", "version": "1.0.0", "source": None}] + [
                {"id": n, "name": n, "version": "1.0.0", "source": SOURCE} for n in names[state]]
            nodes = [{"id": n, "features": [], "deps": [edge(d) for d in deps[state].get(n, [])]}
                     for n in ["app"] + names[state]]
            return {"packages": packages, "resolve": {"nodes": nodes}}
        distribution = root / "core/distribution"
        distribution.mkdir(parents=True)
        (root / "core/Cargo.toml").write_text('[workspace]\nmembers=[]\n')
        (distribution / "shipped-core-features.txt").write_text("")
        (distribution / "inventory.toml").write_text('[[entry]]\nkind="bin"\npackage="app"\ntargets=["windows-x86_64"]\n')
        (root / refresh.LOCK_RELATIVE_PATH).write_bytes(lock("new"))
        closure = {("digest", "1.0.0"), ("oldtz", "1.0.0"), ("clock", "1.0.0")}
        index_rows, members, notice_texts = refresh.added_package_rows(
            [rows[n] for n in ("digest", "oldtz", "clock", "holder")],
            {(n, "1.0.0"): {"license": "MIT"} for n in ("digest", "oldtz", "clock", "holder")},
            prior_vendor, frozenset(closure))
        notices, spans = refresh.render_notices(notice_texts)
        (root / refresh.NOTICES_RELATIVE_PATH).write_bytes(notices)
        archive = root / "prior.tar.gz"
        archive_members = {"Cargo.lock": lock("old"),
                           refresh.GRAPH_MEMBER_NAME: json.dumps({"graph": refresh.normalize_graph(metadata("old"))}).encode(),
                           **members}
        with tarfile.open(archive, "w:gz") as tar:
            for name, content in archive_members.items():
                info = tarfile.TarInfo(name)
                info.size = len(content)
                tar.addfile(info, io.BytesIO(content))
        old_external = [rows[n] for n in names["old"]]
        index = {"schema": "solstone.windows-rust-notices.v2", "packages": index_rows,
                 "notices_sha256": refresh.sha256_bytes(notices), "notice_texts": spans,
                 "cargo_lock_sha256": refresh.sha256_bytes(lock("old")),
                 "population": {"source_sha256": refresh.external_population_sha256(old_external),
                                "source_package_count": 4, "windows_notice_package_count": 3},
                 "dependency_source_companion": {"filename": archive.name, "bytes": archive.stat().st_size,
                                                 "sha256": refresh.sha256_file(archive)}}
        (root / refresh.INDEX_RELATIVE_PATH).write_text(json.dumps(index))
        digests = {n: refresh.sha256_bytes(t) for n, t in texts.items()}
        return archive, metadata("new"), new_vendor, digests

    def run_refresh(self, root, archive, metadata, vendor, **kwargs):
        with patch.object(refresh, "query_cargo_metadata", return_value=metadata), \
             patch.object(refresh, "run_cargo_vendor", side_effect=AssertionError("vendor dir given")):
            return refresh.refresh(root, archive, None, root / "out", vendor, **kwargs)

    def reviewed(self, digests, **overrides):
        return {"admissions": frozenset({("newtz", "1.0.0")}),
                "removals": frozenset({("oldtz", "1.0.0")}),
                "departures": frozenset({("clock", "1.0.0")}),
                "text_removals": frozenset({digests["oldtz"], digests["clock"]}), **overrides}

    def test_reviewed_mixed_move_with_a_departure_refreshes_each_half(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, metadata, vendor, digests = self.fixture(root)
            result = self.run_refresh(root, archive, metadata, vendor, **self.reviewed(digests))
            index = result["new_index"]
            population = {row["name"]: row["windows_notice_population"] for row in index["packages"]}
            self.assertEqual(population, {"digest": True, "clock": False, "holder": False, "newtz": True})
            self.assertEqual(index["population"]["windows_notice_package_count"], 2)
            self.assertEqual(index["population"]["source_package_count"], 4)
            self.assertEqual({row["sha256"] for row in index["notice_texts"]}, {digests["digest"], digests["newtz"]})
            self.assertEqual(result["report"]["departed_packages_left_in_lock"], [f"clock@1.0.0 ({SOURCE})"])
            with tarfile.open(root / "out" / index["dependency_source_companion"]["filename"]) as tar:
                names = tar.getnames()
            self.assertFalse(any(n.startswith("vendor/oldtz-") for n in names))
            self.assertIn("vendor/newtz-1.0.0/LICENSE", names)
            self.assertIn("vendor/clock-1.0.0/LICENSE", names)

    def test_mixed_move_refusals(self):
        cases = (
            ({"removals": frozenset()}, "cannot mix|removed or upgraded"),
            ({"admissions": frozenset()}, "cannot mix|removed or upgraded"),
            ({"departures": frozenset()}, "notice closure changed"),
            ({"departures": frozenset({("clock", "2.0.0")})}, "unchanged checksummed"),
            ({"departures": frozenset({("clock", "1.0.0"), ("digest", "1.0.0")})}, "did not leave"),
            ({"text_removals": None}, "referenced by no"),
        )
        for overrides, message in cases:
            with self.subTest(overrides=overrides), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, metadata, vendor, digests = self.fixture(root)
                kwargs = self.reviewed(digests, **overrides)
                if overrides.get("text_removals", 0) is None:
                    kwargs["text_removals"] = frozenset({digests["oldtz"]})
                with self.assertRaisesRegex(refresh.RefreshError, message):
                    self.run_refresh(root, archive, metadata, vendor, **kwargs)

    def test_a_departure_alone_does_not_open_the_mixed_path(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, metadata, vendor, digests = self.fixture(root)
            with self.assertRaisesRegex(refresh.RefreshError, "cannot mix|alongside"):
                self.run_refresh(root, archive, metadata, vendor, **self.reviewed(
                    digests, removals=frozenset(), admissions=frozenset()))


class NoticesRendering(unittest.TestCase):
    def test_texts_are_ordered_by_digest_and_indexed_by_byte_range(self):
        texts = {refresh.sha256_bytes(data): data for data in (b"zeta\n", b"alpha")}
        rendered, index = refresh.render_notices(texts)
        self.assertTrue(rendered.startswith(refresh.NOTICES_HEADER))
        self.assertEqual([row["sha256"] for row in index], sorted(texts))
        for row in index:
            span = rendered[row["byte_start_inclusive"]:row["byte_end_exclusive"]]
            self.assertEqual(span, texts[row["sha256"]])
            self.assertEqual(row["bytes"], len(span))
            heading = f"SHA-256: {row['sha256']}\n\n".encode()
            self.assertEqual(rendered[row["byte_start_inclusive"] - len(heading):row["byte_start_inclusive"]], heading)
        self.assertTrue(rendered.endswith(b"\n\n"))

    def test_text_under_the_wrong_digest_refuses(self):
        with self.assertRaises(refresh.RefreshError):
            refresh.render_notices({"0" * 64: b"text"})


class NoticeClosureCheckTest(unittest.TestCase):
    noticed = f"regex@1.0.0 ({SOURCE})"
    outside = f"serde@1.0.0 ({SOURCE})"
    git_noticed = "pin@1.0.0 (git+https://example.test/pin?tag=v1#aaa)"

    def index(self):
        return {
            "packages": [
                {"identity": self.noticed, "windows_notice_population": True},
                {"identity": self.outside, "windows_notice_population": False},
                {"identity": self.git_noticed, "windows_notice_population": True},
            ]
        }

    def test_an_edge_reaching_a_package_outside_the_notices_is_named(self):
        self.assertEqual(
            refresh.uncovered_notice_closure(self.index(), {self.noticed, self.outside}),
            [self.outside],
        )

    def test_a_closure_inside_the_notices_passes_and_may_shrink(self):
        self.assertEqual(refresh.uncovered_notice_closure(self.index(), {self.noticed}), [])

    def test_a_package_absent_from_the_index_is_named(self):
        unknown = f"new@1.0.0 ({SOURCE})"
        self.assertEqual(refresh.uncovered_notice_closure(self.index(), {unknown}), [unknown])

    def test_a_git_pin_compares_without_its_revision(self):
        moved = "pin@1.0.0 (git+https://example.test/pin?tag=v2#bbb)"
        self.assertEqual(refresh.uncovered_notice_closure(self.index(), {moved}), [])

    def reached(self, *, kind=None, root="solstone-core", index=None):
        """`changed` is reached through our own `reader`, and `away` by nothing."""
        names = [("solstone-core", None), ("reader", None), ("changed", None), ("away", None),
                 ("other", None), ("ffmpeg-sys-next", None), ("regex", SOURCE)]
        dep = lambda name, kind=None: {"name": name, "pkg": name, "dep_kinds": [{"kind": kind, "target": None}]}
        edges = {"solstone-core": [dep("reader"), dep("ffmpeg-sys-next"), dep("regex")], "reader": [dep("changed", kind)]}
        meta = {"packages": [{"id": name, "name": name, "version": "1.0.0", "source": source} for name, source in names],
                "resolve": {"nodes": [{"id": name, "deps": edges.get(name, [])} for name, _ in names]}}
        owned = frozenset({"reader"})
        return list(refresh.unlisted_path_dependencies(meta, [root], owned, index or {}))

    def test_a_changed_package_without_a_row_is_named(self):
        self.assertEqual(self.reached(), ["changed@1.0.0"])
        self.assertEqual(self.reached(kind="build"), ["changed@1.0.0"])

    def test_a_changed_package_that_windows_never_reaches_is_not(self):
        self.assertEqual(self.reached(kind="dev"), [])
        self.assertEqual(self.reached(root="other"), [])

    def test_only_a_noticed_row_for_that_version_counts(self):
        row = {"name": "changed", "version": "1.0.0", "windows_notice_population": True}
        self.assertEqual(self.reached(index={"path_dependencies": [row]}), [])
        for wrong in ({"version": "1.0.1"}, {"windows_notice_population": False}):
            self.assertEqual(self.reached(index={"path_dependencies": [{**row, **wrong}]}), ["changed@1.0.0"])

    def test_the_check_says_both(self):
        with (patch.object(refresh, "query_cargo_metadata", return_value={}),
              patch.object(refresh, "windows_roots", return_value=[]),
              patch.object(refresh, "load_index", return_value=self.index()),
              patch.object(refresh, "selected_external_identities") as closure,
              patch.object(refresh, "unlisted_path_dependencies") as unlisted):
            for found in ({}, {"changed@1.0.0": "changed/Cargo.toml"}):
                for more in (set(), {f"new@1.0.0 ({SOURCE})"}):
                    unlisted.return_value, closure.return_value = found, {self.noticed} | more
                    said = io.StringIO()
                    with contextlib.redirect_stderr(said):
                        self.assertEqual(refresh.check_notice_closure(refresh.ROOT), int(bool(found or more)))
                    self.assertEqual("changed@1.0.0" in said.getvalue(), bool(found))
                    self.assertEqual("new@1.0.0" in said.getvalue(), bool(more))

    def test_the_check_needs_no_prior_archive(self):
        with patch.object(refresh, "check_notice_closure", return_value=0) as check:
            self.assertEqual(refresh.main(["--check-closure"]), 0)
        check.assert_called_once()


class VendoredPathDependencyTree(unittest.TestCase):
    """A reviewed change under core/vendor/<name>/ is carried by name: the archive tree becomes the checkout's."""

    LICENCE = b"shim licence\n"
    IDENTITY = "shim@1.0.0 (path+core/vendor/shim)"

    def tree(self, **changes):
        files = {"Cargo.toml": b'[package]\nname="shim"\nversion="1.0.0"\n', "LICENSE": self.LICENCE,
                 "ORIGIN.toml": b"origin = 1\n", "src/lib.rs": b"fn old() {}\n", "src/gone.rs": b"gone\n"}
        files.update(changes)
        files = {k: v for k, v in files.items() if v is not None}
        if files.get("ORIGIN.toml") == b"origin = 1\n":  # the tree records its own digest, as core/vendor/velopack does
            files["ORIGIN.toml"] = f'patched_tree_sha256 = "{refresh.vendored_tree_sha256(files)}"\n'.encode()
        return files

    def fixture(self, root, checkout, *, prior_tree=None, index_tree=None, include_prior_tree=True, extra_rows=()):
        lock = (b'version=4\n[[package]]\nname="app"\nversion="1.0.0"\n[[package]]\nname="outside"\nversion="1.0.0"\n'
                b'source="' + SOURCE.encode() + b'"\nchecksum="' + b"b" * 64 + b'"\n')
        outside = {**package("outside", source=SOURCE), "checksum": "b" * 64}
        meta = {"packages": [{**package("app"), "id": "app", "source": None}, {**outside, "id": "outside"}],
                "resolve": {"nodes": [{"id": "app", "features": [], "deps": []},
                                      {"id": "outside", "features": [], "deps": []}]}}
        distribution = root / "core/distribution"
        distribution.mkdir(parents=True)
        (root / "core/Cargo.toml").write_text("[workspace]\nmembers=[]\n")
        (distribution / "shipped-core-features.txt").write_text("")
        (distribution / "inventory.toml").write_text('[[entry]]\nkind="bin"\npackage="app"\ntargets=["windows-x86_64"]\n')
        (root / refresh.LOCK_RELATIVE_PATH).write_bytes(lock)
        for name, content in checkout.items():
            path = root / "core/vendor/shim" / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
        digest = refresh.sha256_bytes(self.LICENCE)
        notices, spans = refresh.render_notices({digest: self.LICENCE})
        (root / refresh.NOTICES_RELATIVE_PATH).write_bytes(notices)
        prior_tree = self.tree() if prior_tree is None else prior_tree
        members = {"Cargo.lock": lock, refresh.GRAPH_MEMBER_NAME: json.dumps({"graph": refresh.normalize_graph(meta)}).encode(),
                   "vendor/outside-1.0.0/Cargo.toml": b'[package]\nname="outside"\nversion="1.0.0"\n',
                   "vendor/outside-1.0.0/.cargo-checksum.json": json.dumps({"package": "b" * 64, "files": {
                       "Cargo.toml": refresh.sha256_bytes(b'[package]\nname="outside"\nversion="1.0.0"\n')}}).encode()}
        if include_prior_tree:
            members.update({f"path-dependencies/shim/{k}": v for k, v in prior_tree.items()})
        tree = refresh.vendored_tree_sha256(prior_tree) if index_tree is None else refresh.vendored_tree_sha256(index_tree)
        path_rows = [{"identity": self.IDENTITY, "name": "shim", "version": "1.0.0",
                      "source": "path+core/vendor/shim", "source_tree_member": "path-dependencies/shim/",
                      "patched_tree_sha256": tree, "windows_notice_population": True,
                      "notice_references": [{"bytes": len(self.LICENCE), "sha256": digest, "source": {
                          "kind": "shipped-license", "member": "LICENSE",
                          "path": "core/distribution/licenses/shim/LICENSE"}}]}]
        path_trees = {self.IDENTITY: tree}
        for pkg_name, pkg_checkout, pkg_prior, pkg_index in extra_rows:
            pkg_id = f"{pkg_name}@1.0.0 (path+core/vendor/{pkg_name})"
            for name, content in pkg_checkout.items():
                path = root / "core/vendor" / pkg_name / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(content)
            members.update({f"path-dependencies/{pkg_name}/{k}": v for k, v in pkg_prior.items()})
            pkg_digest = refresh.vendored_tree_sha256(pkg_index)
            path_rows.append({"identity": pkg_id, "name": pkg_name, "version": "1.0.0",
                              "source": f"path+core/vendor/{pkg_name}",
                              "source_tree_member": f"path-dependencies/{pkg_name}/",
                              "patched_tree_sha256": pkg_digest, "windows_notice_population": True,
                              "notice_references": [{"bytes": len(self.LICENCE), "sha256": digest, "source": {
                                  "kind": "shipped-license", "member": "LICENSE",
                                  "path": f"core/distribution/licenses/{pkg_name}/LICENSE"}}]})
            path_trees[pkg_id] = pkg_digest
        archive = root / "prior.tar.gz"
        with tarfile.open(archive, "w:gz") as tar:
            for name, content in members.items():
                info = tarfile.TarInfo(name)
                info.size, info.mode = len(content), 0o644
                tar.addfile(info, io.BytesIO(content))
        index = {"packages": [{**outside, "identity": f"outside@1.0.0 ({SOURCE})", "windows_notice_population": False,
                               "notice_references": []}],
                 "path_dependencies": path_rows,
                 "path_dependency_trees": path_trees,
                 "notices_sha256": refresh.sha256_bytes(notices), "notice_texts": spans,
                 "cargo_lock_sha256": refresh.sha256_bytes(lock),
                 "population": {"source_sha256": refresh.external_population_sha256([outside]), "source_package_count": 1,
                                "windows_notice_package_count": 0},
                 "dependency_source_companion": {"filename": archive.name, "bytes": archive.stat().st_size,
                                                 "sha256": refresh.sha256_file(archive)}}
        (root / refresh.INDEX_RELATIVE_PATH).write_text(json.dumps(index))
        return archive, meta, tree

    def run_refresh(self, root, archive, meta, **kwargs):
        with patch.object(refresh, "query_cargo_metadata", return_value=meta), \
             patch.object(refresh, "run_cargo_vendor", side_effect=AssertionError("no vendor run")):
            return refresh.refresh(root, archive, None, root / "out", **kwargs)

    def members(self, archive):
        with tarfile.open(archive) as tar:
            return {m.name: tar.extractfile(m).read() for m in tar if m.isfile()}

    def test_named_tree_move_makes_the_archive_tree_the_checkouts(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            checkout = self.tree(**{"src/lib.rs": b"fn new() {}\n", "src/added.rs": b"added\n", "src/gone.rs": None})
            archive, meta, old_tree = self.fixture(root, checkout)
            prior = self.members(archive)
            result = self.run_refresh(root, archive, meta, path_tree_admissions=frozenset({("shim", "1.0.0")}))
            new_tree = refresh.vendored_tree_sha256(checkout)
            name = result["new_index"]["dependency_source_companion"]["filename"]
            self.assertTrue(name.endswith(f"-{new_tree[:12]}.tar.gz"), name)
            got = self.members(root / "out" / name)
            self.assertEqual({k[len("path-dependencies/shim/"):]: v for k, v in got.items()
                              if k.startswith("path-dependencies/shim/")}, checkout)
            kept = lambda m: {k: v for k, v in m.items()
                              if not k.startswith("path-dependencies/") and k != refresh.GRAPH_MEMBER_NAME}
            self.assertEqual(kept(got), kept(prior))
            row = result["new_index"]["path_dependencies"][0]
            self.assertEqual(row["patched_tree_sha256"], new_tree)
            self.assertEqual(result["new_index"]["path_dependency_trees"], {self.IDENTITY: new_tree})
            self.assertIsNone(result["new_notices"])
            moved = result["report"]["path_dependency_tree_moves"]
            self.assertEqual([(m["from_tree_sha256"], m["to_tree_sha256"], m["substituted_members"], m["added_members"],
                               m["removed_members"]) for m in moved],
                             [(old_tree, new_tree, ["ORIGIN.toml", "src/lib.rs"], ["src/added.rs"], ["src/gone.rs"])])

    def test_unchanged_tree_is_a_no_op_and_keeps_the_name(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, meta, tree = self.fixture(root, self.tree())
            result = self.run_refresh(root, archive, meta)
            self.assertNotIn(tree[:12], result["new_index"]["dependency_source_companion"]["filename"])
            self.assertEqual(result["report"]["path_dependency_tree_moves"], [])

    def test_refusals(self):
        moved = {"src/lib.rs": b"fn new() {}\n"}
        for name, checkout, admitted, message in (
            ("unnamed move", self.tree(**moved), frozenset(), "--admit-path-dependency-tree shim@1.0.0"),
            ("named but unchanged", self.tree(), frozenset({("shim", "1.0.0")}), "unchanged"),
            ("unknown name", self.tree(), frozenset({("other", "1.0.0")}), "no vendored path dependency"),
            ("licence change", self.tree(LICENSE=b"other licence\n", **moved), frozenset({("shim", "1.0.0")}), "licence member"),
            ("stray file", {**self.tree(**moved), "src/stray.rs": b"not reviewed\n"}, frozenset({("shim", "1.0.0")}),
             "not the one its ORIGIN.toml"),
            ("renamed manifest", self.tree(**{"Cargo.toml": b'[package]\nname="shim"\nversion="2.0.0"\n'}),
             frozenset({("shim", "1.0.0")}), "no longer names"),
        ):
            with self.subTest(name), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, meta, _ = self.fixture(root, checkout)
                with self.assertRaisesRegex(refresh.RefreshError, message):
                    self.run_refresh(root, archive, meta, path_tree_admissions=admitted)
                self.assertFalse((root / "out").exists())

    def reached(self, root, *, kind=None, **changes):
        """The same fixture, and `app` now also reads with the changed package `reader`."""
        tree = self.tree(**{"Cargo.toml": b'[package]\nname="reader"\nversion="1.0.0"\nlicense="Apache-2.0 OR MIT"\n',
                            "LICENSE": None, "LICENSE-MIT": b"mit of reader\n", "LICENSE-APACHE": self.LICENCE, **changes})
        archive, meta, _ = self.fixture(root, self.tree())
        for name, content in tree.items():
            path = root / "core/vendor/reader" / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
        meta["packages"].append({**package("reader"), "id": "reader", "source": None,
                                 "manifest_path": str(root / "core/vendor/reader/Cargo.toml")})
        meta["resolve"]["nodes"].append({"id": "reader", "features": [], "deps": []})
        meta["resolve"]["nodes"][0]["deps"] = [
            {"name": "reader", "pkg": "reader", "dep_kinds": [{"kind": kind, "target": None}]}]
        return archive, meta, tree

    def test_a_changed_package_is_added_by_name(self):
        named = frozenset({("reader", "1.0.0")})
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, meta, tree = self.reached(root)
            prior = self.members(archive)
            result = self.run_refresh(root, archive, meta, path_additions=named)
            index, digest = result["new_index"], refresh.vendored_tree_sha256(tree)
            identity = "reader@1.0.0 (path+core/vendor/reader)"
            self.assertEqual(index["path_dependency_trees"][identity], digest)
            reader, shim = index["path_dependencies"]
            self.assertEqual((reader["identity"], shim["identity"]), (identity, self.IDENTITY))
            self.assertEqual(reader["windows_notice_population"], True)
            notices = result["new_notices"]
            for reference in reader["notice_references"]:
                self.assertEqual((root / reference["source"]["path"]).read_bytes(), tree[reference["source"]["member"]])
                span = next(row for row in index["notice_texts"] if row["sha256"] == reference["sha256"])
                self.assertEqual(notices[span["byte_start_inclusive"]:span["byte_end_exclusive"]],
                                 tree[reference["source"]["member"]])
            self.assertEqual(len(reader["notice_references"]), 2)
            self.assertEqual(index["notices_sha256"], refresh.sha256_bytes(notices))
            name = index["dependency_source_companion"]["filename"]
            self.assertTrue(name.endswith(f"-{digest[:12]}.tar.gz"), name)
            got = self.members(root / "out" / name)
            new = {f"path-dependencies/reader/{member}": data for member, data in tree.items()}
            self.assertEqual({k: v for k, v in got.items() if k != refresh.GRAPH_MEMBER_NAME},
                             {k: v for k, v in {**prior, **new}.items() if k != refresh.GRAPH_MEMBER_NAME})
            self.assertEqual([row["identity"] for row in result["report"]["added_path_dependencies"]], [identity])

            # The next refresh has it, and nobody names it again.
            (root / refresh.INDEX_RELATIVE_PATH).write_text(json.dumps(index))
            (root / refresh.NOTICES_RELATIVE_PATH).write_bytes(notices)
            again = root / "again.tar.gz"
            (root / "out" / name).rename(again)
            index["dependency_source_companion"]["filename"] = again.name
            (root / refresh.INDEX_RELATIVE_PATH).write_text(json.dumps(index))
            self.assertEqual(self.run_refresh(root, again, meta)["report"]["added_path_dependencies"], [])
            with self.assertRaisesRegex(refresh.RefreshError, "newly reaches"):
                self.run_refresh(root, again, meta, path_additions=named)

    def test_a_changed_package_that_is_not_added(self):
        named = frozenset({("reader", "1.0.0")})
        manifest = '[package]\nname="reader"\nversion="{}"\nlicense="{}"\n'
        for label, kind, changes, admitted, message in (
            ("unnamed", None, {}, frozenset(), "--admit-path-dependency-addition"),
            ("another version", None, {}, frozenset({("reader", "2.0.0")}), "--admit-path-dependency-addition"),
            ("not reached", "dev", {}, named, "newly reaches"),
            ("another manifest", None, {"Cargo.toml": manifest.format("2.0.0", "MIT").encode()}, named, "doesn't name"),
            ("copyleft", None, {"Cargo.toml": manifest.format("1.0.0", "MIT OR GPL-3.0-only").encode()}, named, "permissive"),
            ("no text", None, {"LICENSE-MIT": None, "LICENSE-APACHE": None}, named, "no licence text"),
            ("stray file", None, {"ORIGIN.toml": b'patched_tree_sha256 = "0"\n'}, named, "not the one its ORIGIN.toml"),
        ):
            with self.subTest(label), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, meta, _ = self.reached(root, kind=kind, **changes)
                with self.assertRaisesRegex(refresh.RefreshError, message):
                    self.run_refresh(root, archive, meta, path_additions=admitted)
                self.assertFalse((root / "out").exists())

    def test_a_changed_package_is_added_from_where_it_is_built(self):
        named = frozenset({("reader", "1.0.0")})
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, meta, _ = self.reached(root)
            meta["packages"][-1]["manifest_path"] = str(root / "core/vendor/reader-two/Cargo.toml")
            with self.assertRaisesRegex(refresh.RefreshError, "is built from .*reader-two"):
                self.run_refresh(root, archive, meta, path_additions=named)

    def test_nothing_of_an_added_package_is_in_the_archive_already(self):
        named = frozenset({("reader", "1.0.0")})
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, meta, _ = self.reached(root)
            members = {**self.members(archive), "path-dependencies/reader/src/old.rs": b"fn old() {}\n"}
            with tarfile.open(archive, "w:gz") as tar:
                for name, data in members.items():
                    info = tarfile.TarInfo(name)
                    info.size = len(data)
                    tar.addfile(info, io.BytesIO(data))
            index_path = root / refresh.INDEX_RELATIVE_PATH
            index = json.loads(index_path.read_text())
            index["dependency_source_companion"] |= {
                "bytes": archive.stat().st_size, "sha256": refresh.sha256_bytes(archive.read_bytes())}
            index_path.write_text(json.dumps(index))
            with self.assertRaisesRegex(refresh.RefreshError, "already, and no row"):
                self.run_refresh(root, archive, meta, path_additions=named)
            self.assertFalse(list((root / "out").glob("*.tar.gz")))

    def test_a_moved_tree_brings_no_licence_file_that_the_row_lacks(self):
        for name in ("NOTICE", "LICENSES/MIT.txt"):
            with self.subTest(name), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, meta, _ = self.fixture(root, self.tree(**{name: b"more\n"}), prior_tree=self.tree())
                with self.assertRaisesRegex(refresh.RefreshError, "that its row doesn't"):
                    self.run_refresh(root, archive, meta, path_tree_admissions=frozenset({("shim", "1.0.0")}))

    def test_refuses_stale_prior_archive_even_when_checkout_matches_index(self):
        old_tree = self.tree()
        new_tree = self.tree(**{"src/lib.rs": b"fn new() {}\n"})
        old_digest = refresh.vendored_tree_sha256(old_tree)
        new_digest = refresh.vendored_tree_sha256(new_tree)
        for label, admitted in (
            ("unadmitted", frozenset()),
            ("admitted", frozenset({("shim", "1.0.0")})),
        ):
            with self.subTest(label), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, meta, _ = self.fixture(root, new_tree, prior_tree=old_tree, index_tree=new_tree)
                with self.assertRaises(refresh.RefreshError) as ctx:
                    self.run_refresh(root, archive, meta, path_tree_admissions=admitted)
                msg = str(ctx.exception)
                self.assertIn(self.IDENTITY, msg)
                self.assertIn("path-dependencies/shim/", msg)
                self.assertIn(old_digest, msg)
                self.assertIn(new_digest, msg)
                self.assertFalse((root / "out").exists())

    def test_refuses_missing_prior_archive_tree_when_unmoved(self):
        tree = self.tree()
        digest = refresh.vendored_tree_sha256(tree)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, meta, _ = self.fixture(root, tree, prior_tree=tree, index_tree=tree, include_prior_tree=False)
            with self.assertRaises(refresh.RefreshError) as ctx:
                self.run_refresh(root, archive, meta)
            msg = str(ctx.exception)
            self.assertIn(self.IDENTITY, msg)
            self.assertIn("path-dependencies/shim/", msg)
            self.assertIn(digest, msg)
            self.assertFalse((root / "out").exists())

    def test_refuses_stale_prior_archive_on_moved_and_multi_row_indexes(self):
        stale = self.tree(**{"src/lib.rs": b"fn stale() {}\n"})
        indexed = self.tree()
        checkout = self.tree(**{"src/lib.rs": b"fn new() {}\n"})
        stale_digest = refresh.vendored_tree_sha256(stale)
        indexed_digest = refresh.vendored_tree_sha256(indexed)
        for label, admitted in (("unadmitted", frozenset()), ("admitted", frozenset({("shim", "1.0.0")}))):
            with self.subTest(f"moved-{label}"), tempfile.TemporaryDirectory() as tmp:
                root = Path(tmp)
                archive, meta, _ = self.fixture(root, checkout, prior_tree=stale, index_tree=indexed)
                with self.assertRaises(refresh.RefreshError) as ctx:
                    self.run_refresh(root, archive, meta, path_tree_admissions=admitted)
                msg = str(ctx.exception)
                self.assertIn(self.IDENTITY, msg)
                self.assertIn("path-dependencies/shim/", msg)
                self.assertIn(stale_digest, msg)
                self.assertIn(indexed_digest, msg)
                self.assertFalse((root / "out").exists())

        other_old = self.tree(**{"Cargo.toml": b'[package]\nname="other"\nversion="1.0.0"\n'})
        other_new = self.tree(**{"Cargo.toml": b'[package]\nname="other"\nversion="1.0.0"\n',
                                 "src/lib.rs": b"fn hand_edited() {}\n"})
        with self.subTest("multi-row-unmoved-stale"), tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, meta, _ = self.fixture(
                root,
                checkout,
                prior_tree=indexed,
                index_tree=indexed,
                extra_rows=(("other", other_new, other_old, other_new),),
            )
            with self.assertRaises(refresh.RefreshError) as ctx:
                self.run_refresh(root, archive, meta, path_tree_admissions=frozenset({("shim", "1.0.0")}))
            msg = str(ctx.exception)
            self.assertIn("other@1.0.0 (path+core/vendor/other)", msg)
            self.assertIn("path-dependencies/other/", msg)
            self.assertIn(refresh.vendored_tree_sha256(other_old), msg)
            self.assertIn(refresh.vendored_tree_sha256(other_new), msg)
            self.assertFalse((root / "out").exists())

    def test_refuses_path_row_missing_digest_or_intra_index_drift(self):
        with self.subTest("missing-patched-tree-sha256"), tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, meta, _ = self.fixture(root, self.tree())
            index_path = root / refresh.INDEX_RELATIVE_PATH
            index = json.loads(index_path.read_text())
            del index["path_dependencies"][0]["patched_tree_sha256"]
            index_path.write_text(json.dumps(index))
            with self.assertRaisesRegex(refresh.RefreshError, "missing patched_tree_sha256"):
                self.run_refresh(root, archive, meta)
            self.assertFalse((root / "out").exists())

        with self.subTest("intra-index-drift"), tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, meta, _ = self.fixture(root, self.tree())
            index_path = root / refresh.INDEX_RELATIVE_PATH
            index = json.loads(index_path.read_text())
            index["path_dependency_trees"][self.IDENTITY] = "0" * 64
            index_path.write_text(json.dumps(index))
            with self.assertRaisesRegex(refresh.RefreshError, "path_dependency_trees"):
                self.run_refresh(root, archive, meta)
            self.assertFalse((root / "out").exists())

        with self.subTest("orphan-path-dependency-tree"), tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, meta, _ = self.fixture(root, self.tree())
            index_path = root / refresh.INDEX_RELATIVE_PATH
            index = json.loads(index_path.read_text())
            index["path_dependency_trees"]["ghost@1.0.0 (path+core/vendor/ghost)"] = "0" * 64
            index_path.write_text(json.dumps(index))
            with self.assertRaisesRegex(refresh.RefreshError, "untracked identities"):
                self.run_refresh(root, archive, meta)
            self.assertFalse((root / "out").exists())

        with self.subTest("bare-prefix-regular-file"), tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            archive, meta, _ = self.fixture(root, self.tree())
            members = self.members(archive)
            members["path-dependencies/shim"] = b"not a dir"
            with tarfile.open(archive, "w:gz") as tar:
                for name, content in members.items():
                    info = tarfile.TarInfo(name)
                    info.size, info.mode = len(content), 0o644
                    tar.addfile(info, io.BytesIO(content))
            index_path = root / refresh.INDEX_RELATIVE_PATH
            index = json.loads(index_path.read_text())
            index["dependency_source_companion"]["bytes"] = archive.stat().st_size
            index["dependency_source_companion"]["sha256"] = refresh.sha256_file(archive)
            index_path.write_text(json.dumps(index))
            with self.assertRaisesRegex(refresh.RefreshError, "is not a directory"):
                self.run_refresh(root, archive, meta)
            self.assertFalse((root / "out").exists())

        with self.subTest("overlapping-prefixes"), tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            sub_tree = self.tree(**{"Cargo.toml": b'[package]\nname="sub"\nversion="1.0.0"\n'})
            archive, meta, _ = self.fixture(
                root,
                self.tree(),
                extra_rows=(("sub", sub_tree, sub_tree, sub_tree),),
            )
            index_path = root / refresh.INDEX_RELATIVE_PATH
            index = json.loads(index_path.read_text())
            index["path_dependencies"][1]["source_tree_member"] = "path-dependencies/shim/sub/"
            index_path.write_text(json.dumps(index))
            with self.assertRaisesRegex(refresh.RefreshError, "overlapping source_tree_member"):
                self.run_refresh(root, archive, meta)
            self.assertFalse((root / "out").exists())


class VendoredCrateOutsideWindows(unittest.TestCase):
    """Our changed copy of a PDF parser joins the lock, and isn't built for Windows."""

    def lay_out(self, root, *, name="hayro-syntax", reached=False, source="// ours\n",
                manifest_name=None, manifest_version="0.10.0", origin=True):
        base = VendoredPathDependencyTree()
        archive, meta, _ = base.fixture(root, base.tree())
        vendor = root / "core/vendor" / name
        (vendor / "src").mkdir(parents=True)
        (vendor / "Cargo.toml").write_text(
            f'[package]\nname = "{manifest_name or name}"\nversion = "{manifest_version}"\n')
        (vendor / "src/lib.rs").write_text("// ours\n")
        # Recorded after the manifest, so a wrong name or version still has a matching digest.
        if origin:
            tree = refresh.vendored_tree_sha256(refresh.vendored_tree_files(vendor))
            (vendor / "ORIGIN.toml").write_text(f'patched_tree_sha256 = "{tree}"\n')
        (vendor / "src/lib.rs").write_text(source)
        lock = root / refresh.LOCK_RELATIVE_PATH
        lock.write_text(
            lock.read_text().replace('name="app"\nversion="1.0.0"\n',
                                     f'name="app"\nversion="1.0.0"\ndependencies=["{name}"]\n')
            + f'[[package]]\nname="{name}"\nversion="0.10.0"\n'
        )
        meta["packages"].append({**package(name, "0.10.0"), "id": name, "source": None})
        meta["resolve"]["nodes"].append({"id": name, "features": [], "deps": []})
        if reached:
            meta["resolve"]["nodes"][0]["deps"] = [
                {"name": name, "pkg": name, "dep_kinds": [{"kind": None, "target": None}]}
            ]
        return base, archive, meta

    def refresh(self, root, **options):
        base, archive, meta = self.lay_out(root, **options)
        return base.run_refresh(root, archive, meta)

    def test_it_changes_no_windows_notice(self):
        with tempfile.TemporaryDirectory() as temporary:
            result = self.refresh(Path(temporary))
            self.assertIsNone(result["new_notices"])
            self.assertEqual([row["name"] for row in result["new_index"]["path_dependencies"]], ["shim"])

    def test_refusals(self):
        for options, message in (
            ({"reached": True}, "reaches changed package"),
            ({"source": "// somebody's\n"}, "is not the 0.10.0 tree"),
            ({"manifest_name": "hayro-syntax-fork"}, "is not the 0.10.0 tree"),
            ({"manifest_version": "0.10.1"}, "is not the 0.10.0 tree"),
            ({"origin": False}, "is not the 0.10.0 tree"),
            ({"name": "somebody-elses"}, "crate was added"),
        ):
            with self.subTest(options), tempfile.TemporaryDirectory() as temporary:
                with self.assertRaisesRegex(refresh.RefreshError, message):
                    self.refresh(Path(temporary), **options)

    def test_check_closure_refuses_it_only_once_windows_reaches_it(self):
        for reached, status, message in (
            (False, 0, "Windows notice closure covered"),
            (True, 1, "Windows reaches changed package(s) ['hayro-syntax@0.10.0']"),
        ):
            with self.subTest(reached=reached), tempfile.TemporaryDirectory() as temporary:
                root = Path(temporary)
                _, _, meta = self.lay_out(root, reached=reached)
                output = io.StringIO()
                with patch.object(refresh, "query_cargo_metadata", return_value=meta), \
                     redirect_stdout(output), redirect_stderr(output):
                    self.assertEqual(refresh.main(["--repo", str(root), "--check-closure"]), status)
                self.assertIn(message, output.getvalue())


if __name__ == "__main__":
    unittest.main()

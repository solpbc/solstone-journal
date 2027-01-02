#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

import json
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import distribution_rust_notices as notices


class NoticePathDependencyTests(unittest.TestCase):
    def test_unknown_path_dependency_is_refused_in_the_actual_closure_walk(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            dist = root / "core/distribution"
            dist.mkdir(parents=True)
            (root / "core/Cargo.toml").write_text('[workspace]\nmembers = ["crates/owned"]\nexclude = ["external", "crates/solstone-core-service-legacy-evidence"]\n')
            (dist / "inventory.toml").write_text('[[entry]]\nkind="bin"\npackage="owned"\ntargets=["linux-x86_64"]\n')
            def package(name, manifest):
                return {"id": name, "name": name, "version": "1.0.0", "source": None, "manifest_path": str(manifest)}
            metadata = {
                "packages": [package("owned", root / "core/crates/owned/Cargo.toml"),
                             package("unreviewed", root / "core/external/Cargo.toml")],
                "resolve": {"nodes": [{"id": "owned", "deps": [{"pkg": "unreviewed", "dep_kinds": [{"kind": None}]}]},
                                      {"id": "unreviewed", "deps": []}]}
            }
            result = subprocess.CompletedProcess([], 0, stdout=json.dumps(metadata).encode(), stderr=b"")
            with patch.object(notices, "ROOT", root), patch.object(notices, "DIST", dist), \
                 patch.object(notices.subprocess, "run", return_value=result), \
                 patch.object(notices, "shipped_feature_arguments", return_value=[]):
                with self.assertRaisesRegex(RuntimeError, "unaccounted no-source dependency: unreviewed"):
                    notices.closure("linux-x86_64", "x86_64-unknown-linux-gnu")
                metadata["packages"][1]["name"] = "solstone-core-service-legacy-evidence"
                metadata["packages"][1]["manifest_path"] = str(root / "core/crates/solstone-core-service-legacy-evidence/Cargo.toml")
                result.stdout = json.dumps(metadata).encode()
                self.assertEqual(notices.closure("linux-x86_64", "x86_64-unknown-linux-gnu"), ([], {}))

    def test_standalone_inventory_root_is_separate_but_unknown_roots_still_fail(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            dist = root / "core/distribution"
            dist.mkdir(parents=True)
            (root / "core/Cargo.toml").write_text('[workspace]\nmembers=["crates/owned"]\n')
            inventory = (
                '[[entry]]\nkind="bin"\npackage="owned"\ntargets=["linux-x86_64"]\n'
                '[[entry]]\nkind="bin"\npackage="solstone-screen-ocr-helper"\ntargets=["linux-x86_64"]\n'
            )
            (dist / "inventory.toml").write_text(inventory)
            metadata = {
                "packages": [{"id": "owned", "name": "owned", "version": "1.0.0",
                              "source": None, "manifest_path": str(root / "core/crates/owned/Cargo.toml")}],
                "resolve": {"nodes": [{"id": "owned", "deps": []}]},
            }
            result = subprocess.CompletedProcess([], 0, stdout=json.dumps(metadata).encode(), stderr=b"")
            with patch.object(notices, "ROOT", root), patch.object(notices, "DIST", dist), \
                 patch.object(notices.subprocess, "run", return_value=result), \
                 patch.object(notices, "shipped_feature_arguments", return_value=[]):
                self.assertEqual(notices.closure("linux-x86_64", "x86_64-unknown-linux-gnu"), ([], {}))
                (dist / "inventory.toml").write_text(inventory +
                    '[[entry]]\nkind="bin"\npackage="unaccounted"\ntargets=["linux-x86_64"]\n')
                with self.assertRaisesRegex(RuntimeError, "missing inventory binary roots"):
                    notices.closure("linux-x86_64", "x86_64-unknown-linux-gnu")

    def test_old_index_refuses_vendor_and_origin_changed_together(self):
        original_root = notices.ROOT
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            dist = root / "core/distribution"
            for relative in ["core/vendor/velopack", "core/distribution/licenses/velopack"]:
                shutil.copytree(original_root / relative, root / relative)
            lock = root / "core/Cargo.lock"
            lock.write_text("version = 4\n")
            identities = [notices.VELOPACK_IDENTITY]
            metadata = {notices.VELOPACK_IDENTITY: {"name": "velopack", "version": "1.2.0", "source": None}}
            with patch.object(notices, "ROOT", root), patch.object(notices, "DIST", dist), \
                 patch.object(notices, "LOCK", lock), \
                 patch.object(notices, "closure", return_value=(identities, metadata)), \
                 patch.object(notices, "shipped_feature_arguments", return_value=[]):
                notices.write("linux-x86_64", "x86_64-unknown-linux-gnu", {"packages": []}, {})
                notices.check("linux-x86_64", "x86_64-unknown-linux-gnu")
                vendor = root / "core/vendor/velopack"
                before = notices.patched_tree_sha256(vendor)
                source = vendor / "src/bundle.rs"
                source.write_bytes(source.read_bytes() + b"\n")
                after = notices.patched_tree_sha256(vendor)
                origin = vendor / "ORIGIN.toml"
                text = origin.read_text()
                self.assertEqual(text.count(before), 1)
                origin.write_text(text.replace(before, after))
                notices.prove_velopack_provenance()
                with self.assertRaisesRegex(RuntimeError, "Rust notices are missing or stale"):
                    notices.check("linux-x86_64", "x86_64-unknown-linux-gnu")
                # Recorded as it should be, and still no notice has it.
                (vendor / "NOTICE").write_text("Ported from somewhere.\n")
                origin.write_text(text.replace(before, notices.patched_tree_sha256(vendor)))
                with self.assertRaisesRegex(RuntimeError, "velopack has the licence files .*'NOTICE'"):
                    notices.prove_velopack_provenance()

    def test_our_pdf_parser_is_named_with_its_own_tree(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            vendor = root / "core/vendor/hayro-syntax"
            shutil.copytree(notices.ROOT / "core/vendor/hayro-syntax", vendor)
            dist = root / "core/distribution"
            dist.mkdir()
            lock = root / "core/Cargo.lock"
            lock.write_text("version = 4\n")
            identities = [notices.HAYRO_SYNTAX_IDENTITY]
            metadata = {identities[0]: {"name": "hayro-syntax", "version": "0.10.0", "source": None}}
            with patch.object(notices, "ROOT", root), patch.object(notices, "DIST", dist), \
                 patch.object(notices, "LOCK", lock), \
                 patch.object(notices, "closure", return_value=(identities, metadata)), \
                 patch.object(notices, "shipped_feature_arguments", return_value=[]):
                target = ("linux-x86_64", "x86_64-unknown-linux-gnu")
                notices.write(*target, {"packages": []}, {})
                notices.check(*target)
                texts = notices.paths(target[0])[0].read_text()
                self.assertIn("Apache License", texts)
                self.assertIn("The Hayro Authors", texts)
                # What its authors took from others has a notice of its own.
                self.assertIn("Copyright 2012 Mozilla Foundation", texts)
                self.assertIn("Copyright 2014 The Apache Software Foundation", texts)
                for name in ("src/reader.rs", "LICENSE-MIT"):
                    path = vendor / name
                    before = path.read_bytes()
                    path.write_bytes(before + b"\n")
                    with self.assertRaisesRegex(RuntimeError, "mismatch"):
                        notices.check(*target)
                    path.write_bytes(before)
                notices.check(*target)
                # Recorded as it should be, and still no notice has it.
                old = notices.patched_tree_sha256(vendor)
                (vendor / "NOTICE-2").write_text("Ported from somewhere.\n")
                origin = vendor / "ORIGIN.toml"
                origin.write_text(origin.read_text().replace(old, notices.patched_tree_sha256(vendor)))
                with self.assertRaisesRegex(RuntimeError, "licence files .*'NOTICE-2'"):
                    notices.check(*target)


class NoticeProfileRoutingTests(unittest.TestCase):
    def test_default_check_cannot_pass_a_broken_standalone_profile(self):
        with patch("sys.argv", ["notices", "--check", "--target", "linux-x86_64"]), \
             patch.object(notices, "check_bundled_source_notices"), \
             patch.object(notices, "check") as check, \
             patch.object(notices, "check_screen_ocr_notices", side_effect=RuntimeError("helper ledger stale")):
            with self.assertRaisesRegex(RuntimeError, "helper ledger stale"):
                notices.main()
            check.assert_called_once_with("linux-x86_64", "x86_64-unknown-linux-gnu")

    def test_default_write_updates_the_standalone_profile_too(self):
        import io

        with tempfile.TemporaryDirectory() as temporary:
            index = Path(temporary) / "index.json"
            texts = Path(temporary) / "notices.txt"
            index.write_text('{"packages": []}')
            texts.write_bytes(b"")
            with patch("sys.argv", ["notices", "--write", "--target", "linux-x86_64"]), \
                 patch.object(notices, "INDEX", index), patch.object(notices, "NOTICES", texts), \
                 patch.object(notices, "prior_texts", return_value={}), \
                 patch.object(notices, "render", return_value=(b"n", b"i", set())) as render, \
                 patch.object(notices, "publish") as publish, \
                 patch.object(notices, "write_screen_ocr_notices") as helper:
                self.assertEqual(notices.main(), 0)
                render.assert_called_once()
                publish.assert_called_once_with("linux-x86_64", b"n", b"i")
                helper.assert_called_once_with()
            admitted = ["--admit-canonical-licence-text", "emoji@1.0.0",
                        "--canonical-copyright", "emoji@1.0.0", "README.md", "Copyright (c) 2017 A. Author",
                        "--admit-canonical-licence-text", "other@1.0.0", "--canonical-copyright-none", "other@1.0.0"]
            for used in ({("emoji", "1.0.0"), ("other", "1.0.0")}, {("emoji", "1.0.0")}):
                with self.subTest(used=used), \
                     patch("sys.argv", ["notices", "--write", "--target", "linux-x86_64", *admitted]), \
                     patch.object(notices, "INDEX", index), patch.object(notices, "NOTICES", texts), \
                     patch.object(notices, "prior_texts", return_value={}), \
                     patch.object(notices, "render", return_value=(b"n", b"i", used)) as render, \
                     patch.object(notices, "publish") as publish, \
                     patch.object(notices, "write_screen_ocr_notices") as helper, \
                     patch("sys.stderr", new_callable=io.StringIO) as stderr:
                    if len(used) == 2:
                        self.assertEqual(notices.main(), 0)
                        publish.assert_called_once()
                        helper.assert_called_once_with()
                    else:
                        # Refused before any target or the helper profile is written.
                        self.assertEqual(notices.main(), 1)
                        self.assertIn("nothing written", stderr.getvalue())
                        self.assertIn("['other@1.0.0'] were not used", stderr.getvalue())
                        publish.assert_not_called()
                        helper.assert_not_called()
                    self.assertEqual(render.call_args.args[-1], {
                        ("emoji", "1.0.0"): ("README.md", "Copyright (c) 2017 A. Author"),
                        ("other", "1.0.0"): None,
                    })
            for argv in (["--check", *admitted], ["--write", "--screen-ocr", *admitted],
                         ["--write", *admitted[2:]], ["--write", *admitted[:2]]):
                with self.subTest(argv), patch("sys.argv", ["notices", *argv]), \
                     patch("sys.stderr"), self.assertRaises(SystemExit):
                    notices.main()


class ScreenOcrNoticeTests(unittest.TestCase):
    def test_registry_notice_source_uses_metadata_identity_when_cache_has_duplicate_copies(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            cargo_home = root / "cargo"
            first = cargo_home / "registry/src/index-a/block-buffer-0.10.4"
            second = cargo_home / "registry/src/index-b/block-buffer-0.10.4"
            first.mkdir(parents=True)
            second.mkdir(parents=True)
            manifest = second / "Cargo.toml"
            manifest.write_text('[package]\nname="block-buffer"\nversion="0.10.4"\n')
            package = {
                "name": "block-buffer",
                "version": "0.10.4",
                "manifest_path": str(manifest),
            }
            with patch.dict("os.environ", {"CARGO_HOME": str(cargo_home)}):
                self.assertEqual(notices.registry_dir(package), second.resolve())

    def test_registry_row_reads_a_reuse_licenses_directory(self):
        import hashlib
        import io
        import tarfile

        apache = b"Apache License\nVersion 2.0, January 2004\n"
        mit = b"MIT License\n\nCopyright (c) upstream\n"
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            cargo_home = root / "cargo"
            source = cargo_home / "registry/src/index-a/hashify-0.2.9"
            (source / "LICENSES" / "nested").mkdir(parents=True)
            manifest = source / "Cargo.toml"
            manifest.write_text('[package]\nname="hashify"\nversion="0.2.9"\n')
            (source / "LICENSES" / "Apache-2.0.txt").write_bytes(apache)
            (source / "LICENSES" / "MIT.txt").write_bytes(mit)
            (source / "LICENSES" / "nested" / "Other.txt").write_bytes(b"not read")
            buffer = io.BytesIO()
            with tarfile.open(fileobj=buffer, mode="w:gz") as archive:
                for name, data in (("LICENSES/Apache-2.0.txt", apache), ("LICENSES/MIT.txt", mit)):
                    info = tarfile.TarInfo(f"hashify-0.2.9/{name}")
                    info.size = len(data)
                    archive.addfile(info, io.BytesIO(data))
            crate = buffer.getvalue()
            cache = cargo_home / "registry/cache/index-a"
            cache.mkdir(parents=True)
            (cache / "hashify-0.2.9.crate").write_bytes(crate)
            source_id = "registry+https://github.com/rust-lang/crates.io-index"
            lock = root / "Cargo.lock"
            lock.write_text(
                '[[package]]\nname = "hashify"\nversion = "0.2.9"\n'
                f'source = "{source_id}"\nchecksum = "{hashlib.sha256(crate).hexdigest()}"\n'
            )
            package = {
                "name": "hashify", "version": "0.2.9", "source": source_id,
                "license": "Apache-2.0 OR MIT", "manifest_path": str(manifest),
            }
            identity = f"hashify@0.2.9 ({source_id})"
            with patch.dict("os.environ", {"CARGO_HOME": str(cargo_home)}):
                row = notices.new_registry_row(identity, package, lock)
                members = [r["source"]["member"] for r in row["notice_references"]]
                self.assertEqual(members, ["LICENSES/Apache-2.0.txt", "LICENSES/MIT.txt"])
                self.assertEqual(
                    [notices.source_text(r, package) for r in row["notice_references"]],
                    [apache, mit],
                )
        self.assertTrue(notices.registry_notice_member("LICENSE-MIT"))
        self.assertTrue(notices.registry_notice_member("LICENSES/MIT.txt"))
        for bad in ("LICENSES/nested/Other.txt", "../LICENSE", "src/LICENSE", "LICENSES/..", ""):
            self.assertFalse(notices.registry_notice_member(bad), bad)

    def test_canonical_licence_text_round_trips_through_source_text(self):
        source_id = "registry+https://github.com/rust-lang/crates.io-index"
        revision = "e" * 40
        line = "Copyright (c) the emoji authors (https://github.com/upstream/emoji)"
        files = {
            "Cargo.toml": (
                '[package]\nname="emoji"\nversion="1.0.0"\nlicense="MIT"\n'
                'repository="https://github.com/upstream/emoji/"\n'
            ).encode(),
            ".cargo_vcs_info.json": json.dumps(
                {"git": {"sha1": revision}, "path_in_vcs": ""}
            ).encode(),
            "src/lib.rs": b"source\n",
        }

        def upstream(paths):
            tree = {"truncated": False, "tree": [
                {"path": path, "type": "blob", "sha": "1" * 40} for path in paths
            ]}
            url = f"https://api.github.com/repos/upstream/emoji/git/trees/{revision}?recursive=1"
            return lambda requested: (200, json.dumps(tree).encode()) if requested == url else (404, b"")

        self.canonical_registry_case(files, upstream, line, source_id)
        for name, data, message in (("mit.txt", b"MIT\n", "in its crate archive"),
                                    ("assets/helper", b"\x7fELF\x02", "prebuilt object or binary")):
            with self.subTest(name), self.assertRaisesRegex(RuntimeError, message):
                self.canonical_registry_case({**files, name: data}, upstream, line, source_id)

    def canonical_registry_case(self, files, upstream, line, source_id):
        import hashlib
        import io
        import tarfile

        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            cargo_home = root / "cargo"
            source = cargo_home / "registry/src/index-a/emoji-1.0.0"
            for name, data in files.items():
                (source / name).parent.mkdir(parents=True, exist_ok=True)
                (source / name).write_bytes(data)
            buffer = io.BytesIO()
            with tarfile.open(fileobj=buffer, mode="w:gz") as archive:
                for name, data in files.items():
                    info = tarfile.TarInfo(f"emoji-1.0.0/{name}")
                    info.size = len(data)
                    archive.addfile(info, io.BytesIO(data))
            crate = buffer.getvalue()
            cache = cargo_home / "registry/cache/index-a"
            cache.mkdir(parents=True)
            (cache / "emoji-1.0.0.crate").write_bytes(crate)
            lock = root / "Cargo.lock"
            lock.write_text(
                '[[package]]\nname = "emoji"\nversion = "1.0.0"\n'
                f'source = "{source_id}"\nchecksum = "{hashlib.sha256(crate).hexdigest()}"\n'
            )
            package = {"name": "emoji", "version": "1.0.0", "source": source_id,
                       "license": "MIT", "manifest_path": str(source / "Cargo.toml")}
            identity = f"emoji@1.0.0 ({source_id})"
            key = ("emoji", "1.0.0")
            fetch = upstream(["Cargo.toml", "src/lib.rs"])
            with patch.dict("os.environ", {"CARGO_HOME": str(cargo_home)}):
                with self.assertRaisesRegex(RuntimeError, "no licence text found"):
                    notices.new_registry_row(identity, package, lock, fetch=fetch)
                row = notices.new_registry_row(identity, package, lock, canonical={key: None}, fetch=fetch)
                (reference,) = row["notice_references"]
                self.assertEqual(row["license_material"], "canonical-license-text")
                self.assertEqual(reference["source"]["copyright_line"], line)
                self.assertEqual(reference["source"]["copyright_source"], "none stated")
                _, expected = notices.compose_canonical_licence_text("MIT", line)
                self.assertEqual(notices.source_text(reference, package), expected)
                self.assertEqual(reference["sha256"], notices.digest(expected))

                stated = ("README.md line 3", "Copyright (c) 2017 A. Author")
                row = notices.new_registry_row(identity, package, lock, canonical={key: stated}, fetch=fetch)
                text = notices.source_text(row["notice_references"][0], package)
                self.assertIn(b"\n\nCopyright (c) 2017 A. Author\n\n", text)

                with self.assertRaisesRegex(RuntimeError, "upstream holds licence material"):
                    notices.new_registry_row(identity, package, lock, canonical={key: None},
                                             fetch=upstream(["Cargo.toml", "docs/MIT-LICENSE.txt"]))
                tampered = json.loads(json.dumps(reference))
                tampered["source"]["copyright_line"] = "Copyright (c) someone else"
                with self.assertRaisesRegex(RuntimeError, "digest mismatch"):
                    notices.source_text(tampered, package)
                tampered = json.loads(json.dumps(reference))
                tampered["source"]["template_sha256"] = "0" * 64
                with self.assertRaisesRegex(RuntimeError, "does not match its package"):
                    notices.source_text(tampered, package)

    def test_independent_closure_uses_helper_manifest_and_rejects_path_dependencies(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            helper = root / "core/screen-ocr-helper/Cargo.toml"
            helper.parent.mkdir(parents=True)
            helper.write_text('[package]\nname="solstone-screen-ocr-helper"\n')
            oar = root / "oar/Cargo.toml"
            oar.parent.mkdir()
            oar.write_text('[package]\nname="oar-ocr"\n')
            source = notices.screen_ocr_git_source()
            metadata = {
                "packages": [
                    {"id": "helper", "name": "solstone-screen-ocr-helper", "version": "0.1.0",
                     "source": None, "manifest_path": str(helper)},
                    {"id": "oar", "name": "oar-ocr", "version": "0.10.0", "source": source,
                     "license": "Apache-2.0", "manifest_path": str(oar)},
                ],
                "resolve": {"nodes": [
                    {"id": "helper", "deps": [{"pkg": "oar", "dep_kinds": [{"kind": None}]}]},
                    {"id": "oar", "deps": []},
                ]},
            }
            lock = {"package": [{"name": "oar-ocr", "version": "0.10.0", "source": source}]}
            lock_path = root / "Cargo.lock"
            lock_path.write_text("fixture lock")
            result = subprocess.CompletedProcess([], 0, stdout=json.dumps(metadata).encode(), stderr=b"")
            with patch.object(notices, "SCREEN_OCR_MANIFEST", helper), \
                 patch.object(notices, "SCREEN_OCR_LOCK", lock_path), \
                 patch.object(notices.tomllib, "loads", side_effect=lambda text: lock), \
                 patch.object(notices.subprocess, "run", return_value=result) as run:
                identities, packages = notices.screen_ocr_closure(
                    "linux-x86_64", "x86_64-unknown-linux-gnu"
                )
                self.assertEqual(len(identities), 1)
                self.assertEqual(packages[identities[0]]["name"], "oar-ocr")
                self.assertIn(str(helper), run.call_args.args[0])

                metadata["packages"].append({
                    "id": "path-dep", "name": "unowned", "version": "1.0.0",
                    "source": None, "manifest_path": str(root / "unowned/Cargo.toml"),
                })
                metadata["resolve"]["nodes"][0]["deps"].append(
                    {"pkg": "path-dep", "dep_kinds": [{"kind": None}]}
                )
                metadata["resolve"]["nodes"].append({"id": "path-dep", "deps": []})
                result.stdout = json.dumps(metadata).encode()
                with self.assertRaisesRegex(RuntimeError, "unowned path dependency"):
                    notices.screen_ocr_closure("linux-x86_64", "x86_64-unknown-linux-gnu")

    def test_helper_recipe_lock_and_source_directions_are_bound(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            helper = root / "core/screen-ocr-helper"
            distribution = root / "core/distribution"
            helper.mkdir(parents=True)
            distribution.mkdir(parents=True)
            manifest = helper / "Cargo.toml"
            manifest.write_text('[package]\nname="solstone-screen-ocr-helper"\nlicense="AGPL-3.0-only"\n')
            lock = helper / "Cargo.lock"
            source = notices.screen_ocr_git_source()
            lock.write_text(f'[[package]]\nname="oar-ocr"\nversion="0.10.0"\nsource="{source}"\n')
            recipe = helper / "recipe.toml"
            recipe.write_text(
                f'[source]\noar_git="{notices.OAR_URL}"\n'
                f'oar_revision="{notices.OAR_REVISION}"\noar_default_features=false\n'
            )
            directions = helper / "SOURCE-DIRECTIONS.md"
            directions.write_text(" ".join((notices.ORT_SOURCE_URL, notices.ORT_SOURCE_REVISION,
                                             notices.EIGEN_SOURCE_URL, notices.EIGEN_SOURCE_REVISION)))
            with patch.object(notices, "SCREEN_OCR_MANIFEST", manifest), \
                 patch.object(notices, "SCREEN_OCR_LOCK", lock), \
                 patch.object(notices, "SCREEN_OCR_RECIPE", recipe), \
                 patch.object(notices, "SCREEN_OCR_SOURCE_DIRECTIONS", directions):
                notices.verify_screen_ocr_inputs()
                recipe.write_text(recipe.read_text().replace(notices.OAR_REVISION, "0" * 40))
                with self.assertRaisesRegex(RuntimeError, "pinned OAR source"):
                    notices.verify_screen_ocr_inputs()

    def test_screen_ocr_notice_write_and_check_use_separate_files_and_recipe_identity(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            distribution = root / "core/distribution"
            helper = root / "core/screen-ocr-helper"
            distribution.mkdir(parents=True)
            helper.mkdir(parents=True)
            manifest = helper / "Cargo.toml"
            lock = helper / "Cargo.lock"
            recipe = helper / "recipe.toml"
            directions = helper / "SOURCE-DIRECTIONS.md"
            manifest.write_bytes(b"helper manifest")
            lock.write_bytes(b"helper lock")
            recipe.write_bytes(b"helper recipe")
            directions.write_bytes(b"source directions")
            license_text = b"fixture external license\n"
            sha = notices.digest(license_text)
            identity = "fixture@1.0.0 (registry+https://github.com/rust-lang/crates.io-index)"
            package = {"name": "fixture", "version": "1.0.0", "source": "registry+https://github.com/rust-lang/crates.io-index",
                       "license": "MIT"}
            row = {"identity": identity, "license_expression": "MIT", "notice_references": [
                {"sha256": sha, "bytes": len(license_text), "source": {"kind": "fixture"}}
            ]}
            closures = {identity: package}
            recipe_data = {"source": {"oar_revision": notices.OAR_REVISION}}
            with patch.object(notices, "SCREEN_OCR_MANIFEST", manifest), \
                 patch.object(notices, "SCREEN_OCR_LOCK", lock), \
                 patch.object(notices, "SCREEN_OCR_RECIPE", recipe), \
                 patch.object(notices, "SCREEN_OCR_SOURCE_DIRECTIONS", directions), \
                 patch.object(notices, "SCREEN_OCR_NOTICE", distribution / "screen-ocr-rust-NOTICES.txt"), \
                 patch.object(notices, "SCREEN_OCR_INDEX", distribution / "screen-ocr-rust-sources.json"), \
                 patch.object(notices, "verify_screen_ocr_inputs", return_value=(recipe_data, {})), \
                 patch.object(notices, "screen_ocr_closure", return_value=([identity], closures)), \
                 patch.object(notices, "screen_ocr_source_row", return_value=row), \
                 patch.object(notices, "source_text", return_value=license_text):
                notices.write_screen_ocr_notices()
                notices.check_screen_ocr_notices()
                index = json.loads((distribution / "screen-ocr-rust-sources.json").read_bytes())
                self.assertEqual(index["schema"], "solstone.screen-ocr-rust-notices.v1")
                self.assertEqual(index["cargo_lock_sha256"], notices.digest(b"helper lock"))
                self.assertEqual(index["recipe_sha256"], notices.digest(b"helper recipe"))
                self.assertEqual(index["packages"][0]["identity"], identity)
                (distribution / "screen-ocr-rust-NOTICES.txt").write_bytes(b"stale")
                with self.assertRaisesRegex(RuntimeError, "missing or stale"):
                    notices.check_screen_ocr_notices()


if __name__ == "__main__":
    unittest.main()

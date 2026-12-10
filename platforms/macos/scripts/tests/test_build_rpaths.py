"""Build-host rpaths stay out of journal.app (Gatekeeper first launch; 2.0.105 build 157 shipped them)."""

import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

REPO_ROOT = pathlib.Path(__file__).resolve().parents[2]
MAKEFILE = REPO_ROOT / "Makefile"
SCRIPT = REPO_ROOT / "scripts" / "strip-build-rpaths.sh"
BUNDLE_RECIPES = ("bundle-dist-journal",)
SWIFT_EXECUTABLES = ("journal", "solstone-watchdog")


def commands(target: str) -> list[str]:
    """The target's recipe as whole commands, backslash continuations joined."""
    lines, inside = [], False
    for line in MAKEFILE.read_text(encoding="utf-8").splitlines():
        if re.match(rf"^{re.escape(target)}:", line):
            inside = True
            continue
        if inside and line and not line.startswith(("\t", "ifeq", "ifneq", "else", "endif")):
            break
        if inside and line.startswith("\t"):
            lines.append(line.strip())
    out, buf = [], ""
    for line in lines:
        if line.endswith("\\"):
            buf += line[:-1] + " "
            continue
        out.append(buf + line)
        buf = ""
    return out


class BundleRecipeTest(unittest.TestCase):
    def test_each_swift_executable_is_stripped_before_it_is_signed(self):
        for target in BUNDLE_RECIPES:
            cmds = commands(target)
            signs = [i for i, c in enumerate(cmds) if re.match(r"@?codesign --force", c)]
            self.assertTrue(signs, target)
            for exe in SWIFT_EXECUTABLES:
                path = f"journal.app/Contents/MacOS/{exe}"
                with self.subTest(target=target, exe=exe):
                    strips = [i for i, c in enumerate(cmds) if "strip-build-rpaths.sh strip" in c and path in c.split()]
                    self.assertEqual(len(strips), 1, "no strip (or more than one) for this executable")
                    # Helpers are signed by a codesign naming them; the app's executable by the last one.
                    own = [i for i in signs if cmds[i].split()[-1] == path] + [signs[-1]]
                    self.assertLess(strips[0], min(own))

    def test_the_finished_bundle_is_checked(self):
        for target in BUNDLE_RECIPES:
            with self.subTest(target=target):
                cmds = commands(target)
                check = [i for i, c in enumerate(cmds) if c == "@scripts/strip-build-rpaths.sh check journal.app"]
                done = [i for i, c in enumerate(cmds) if "✓ Signed: journal.app" in c]
                last_sign = max(i for i, c in enumerate(cmds) if re.match(r"@?codesign --force", c))
                self.assertEqual(len(check), 1)
                self.assertTrue(last_sign < check[0] < done[0])


@unittest.skipUnless(sys.platform == "darwin" and shutil.which("cc"), "needs a Mac toolchain")
class StripScriptTest(unittest.TestCase):
    def setUp(self):
        self.tmp = pathlib.Path(tempfile.mkdtemp(prefix="rpaths-"))
        self.addCleanup(shutil.rmtree, self.tmp, ignore_errors=True)
        src = self.tmp / "main.c"
        src.write_text("int main(void) { return 0; }\n", encoding="utf-8")
        macos = self.tmp / "T.app" / "Contents" / "MacOS"
        macos.mkdir(parents=True)
        self.exe = macos / "T"
        rpaths = ["/usr/lib/swift", "@executable_path/../Frameworks", "/opt/build host/lib", "/var/run/cryptex/lib"]
        args = ["cc", "-o", str(self.exe), str(src)]
        for rpath in rpaths:
            args += ["-Wl,-rpath," + rpath]
        subprocess.run(args, check=True, capture_output=True)

    def rpaths(self) -> list[str]:
        out = subprocess.run(["otool", "-l", str(self.exe)], check=True, capture_output=True, text=True).stdout
        return re.findall(r"^\s+path (.*) \(offset \d+\)$", out, re.M)

    def script(self, *args: str) -> subprocess.CompletedProcess:
        return subprocess.run([str(SCRIPT), *args], capture_output=True, text=True)

    def test_check_names_the_build_host_rpaths(self):
        result = self.script("check", str(self.tmp / "T.app"))
        self.assertEqual(result.returncode, 1)
        self.assertIn("/opt/build host/lib", result.stderr)
        self.assertIn("/var/run/cryptex/lib", result.stderr)
        self.assertNotIn("rpath /usr/lib/swift", result.stderr)

    def test_strip_keeps_relative_and_system_rpaths_only(self):
        self.assertEqual(self.script("strip", str(self.exe)).returncode, 0)
        self.assertEqual(self.rpaths(), ["/usr/lib/swift", "@executable_path/../Frameworks"])
        self.assertEqual(self.script("check", str(self.tmp / "T.app")).returncode, 0)
        self.assertEqual(self.script("strip", str(self.exe)).returncode, 0)

    def test_unreadable_input_fails(self):
        self.assertEqual(self.script("strip", str(self.tmp / "missing")).returncode, 1)
        self.assertEqual(self.script("check", str(self.tmp / "missing.app")).returncode, 2)


if __name__ == "__main__":
    unittest.main()

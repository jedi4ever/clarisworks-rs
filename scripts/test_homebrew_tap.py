"""Tests for homebrew_tap.py: formula and cask filled from a release's SHA256SUMS."""

import contextlib
import io
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

import homebrew_tap

TAG = "v1.2.3"
NAMES = [
    "cwk-v1.2.3-macos-universal.tar.gz",
    "cwk-v1.2.3-linux-x86_64.tar.gz",
    "cwk-v1.2.3-linux-aarch64.tar.gz",
    "cwk-desktop-v1.2.3-macos-universal.dmg",
    "cwk-desktop-v1.2.3-linux-amd64.deb",
]


def digest(i: int) -> str:
    return f"{i:x}" * 64


SUMS = "".join(f"{digest(i + 1)}  ./{name}\n" for i, name in enumerate(NAMES))


class TapTest(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.dir)
        (self.dir / "SHA256SUMS").write_text(SUMS, encoding="utf-8")

    def run_main(self, *extra: str, sums: str | None = None) -> tuple[int, str]:
        if sums is not None:
            (self.dir / "SHA256SUMS").write_text(sums, encoding="utf-8")
        args = ["--tag", TAG, "--sums", str(self.dir / "SHA256SUMS"), "--out", str(self.dir / "tap")]
        err = io.StringIO()
        with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
            code = homebrew_tap.main(args + list(extra))
        return code, err.getvalue()

    def test_formula_has_each_platforms_archive_and_digest(self):
        self.assertEqual(self.run_main(), (0, ""))
        formula = (self.dir / "tap/Formula/cwk.rb").read_text(encoding="utf-8")
        self.assertIn('version "1.2.3"', formula)
        for i, name in enumerate(NAMES[:3]):
            self.assertIn(f'/releases/download/v1.2.3/{name}"', formula)
            self.assertIn(f'sha256 "{digest(i + 1)}"', formula)
        self.assertIn('system bin/"cwk", "pdf"', formula)
        self.assertNotIn("@", formula.replace("#{bin}", ""))

    def test_cask_has_the_dmg_digest_and_the_gatekeeper_note(self):
        self.assertEqual(self.run_main(), (0, ""))
        cask = (self.dir / "tap/Casks/clarisworks-viewer.rb").read_text(encoding="utf-8")
        self.assertIn('version "1.2.3"', cask)
        self.assertIn(f'sha256 "{digest(4)}"', cask)
        self.assertIn("cwk-desktop-v#{version}-macos-universal.dmg", cask)
        self.assertIn("not notarised", cask)
        self.assertIn('app "ClarisWorks Viewer.app"', cask)

    def test_a_missing_archive_writes_nothing(self):
        sums = "".join(line + "\n" for line in SUMS.splitlines() if "aarch64" not in line)
        code, err = self.run_main(sums=sums)
        self.assertEqual(code, 1)
        self.assertIn("SHA256SUMS has no cwk-v1.2.3-linux-aarch64.tar.gz", err)
        self.assertFalse((self.dir / "tap").exists())

    def test_only_the_formula_without_a_desktop_build(self):
        sums = "".join(line + "\n" for line in SUMS.splitlines() if "desktop" not in line)
        self.assertEqual(self.run_main("--only", "formula", sums=sums), (0, ""))
        self.assertTrue((self.dir / "tap/Formula/cwk.rb").exists())
        self.assertFalse((self.dir / "tap/Casks").exists())

    def test_bad_tags_and_digests_are_refused(self):
        for tag in ["1.2.3", "v1.2", "latest", "v1.2.3;rm"]:
            with self.assertRaises(homebrew_tap.TapError):
                homebrew_tap.version_of(tag)
        self.assertEqual(homebrew_tap.version_of("v1.2.3-rc.1"), "1.2.3-rc.1")
        with self.assertRaises(homebrew_tap.TapError):
            homebrew_tap.parse_sums("xyz  ./cwk-v1.2.3-linux-x86_64.tar.gz\n")

    def test_star_and_plain_names_and_upper_case_digests(self):
        sums = homebrew_tap.parse_sums(f"{'AB' * 32} *a.tar.gz\n{'cd' * 32}  b.dmg\n\n")
        self.assertEqual(sums, {"a.tar.gz": "ab" * 32, "b.dmg": "cd" * 32})

    @unittest.skipUnless(shutil.which("ruby"), "no ruby")
    def test_generated_ruby_parses(self):
        self.assertEqual(self.run_main(), (0, ""))
        for path in ["Formula/cwk.rb", "Casks/clarisworks-viewer.rb"]:
            result = subprocess.run(
                ["ruby", "-c", str(self.dir / "tap" / path)],
                check=False,
                capture_output=True,
                text=True,
                encoding="utf-8",
            )
            self.assertEqual(result.returncode, 0, result.stderr)


if __name__ == "__main__":
    unittest.main()

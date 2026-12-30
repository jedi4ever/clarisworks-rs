"""Tests scripts/install.sh against a fake release server on 127.0.0.1 (ADR 0055).

Run: cd scripts && python3 -m unittest test_install_sh
"""

import functools
import hashlib
import http.server
import io
import os
import pathlib
import subprocess
import tarfile
import tempfile
import threading
import unittest

SCRIPT = pathlib.Path(__file__).resolve().parent / "install.sh"
REPO = "jedi4ever/clarisworks-rs"
FAKE_CWK = b"#!/bin/sh\necho 'cwk 0.2.0 (fake)'\n"


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def archive(tag, platform, binary):
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w:gz") as tar:
        for name, body, mode in (("README.md", b"readme", 0o644), ("cwk", binary, 0o755)):
            info = tarfile.TarInfo(f"cwk-{tag}-{platform}/{name}")
            info.size, info.mode = len(body), mode
            tar.addfile(info, io.BytesIO(body))
    return data.getvalue()


def publish(root, tag, platforms=("linux-x86_64", "macos-universal"), bad_sum=False):
    folder = root / REPO / "releases" / "download" / tag
    folder.mkdir(parents=True, exist_ok=True)
    sums = []
    for platform in platforms:
        name = f"cwk-{tag}-{platform}.tar.gz"
        body = archive(tag, platform, FAKE_CWK)
        (folder / name).write_bytes(body)
        digest = "0" * 64 if bad_sum else hashlib.sha256(body).hexdigest()
        sums.append(f"{digest}  ./{name}\n")
    (folder / "SHA256SUMS").write_text("".join(sums))


def set_latest(root, tag):
    latest = root / "repos" / REPO / "releases" / "latest"
    latest.parent.mkdir(parents=True, exist_ok=True)
    # Pretty-printed like GitHub's API: the script reads tag_name from its own line.
    latest.write_text(f'{{\n  "url": "x",\n  "tag_name": "{tag}",\n  "name": "cwk {tag}"\n}}\n')


class InstallScriptTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self.tmp.name) / "server"
        self.root.mkdir()
        self.dest = pathlib.Path(self.tmp.name) / "bin"
        handler = functools.partial(QuietHandler, directory=str(self.root))
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.base = f"http://127.0.0.1:{self.server.server_address[1]}"

    def tearDown(self):
        self.server.shutdown()
        self.server.server_close()
        self.tmp.cleanup()

    def install(self, *args, os_name="Linux", arch="x86_64", **env):
        environment = {
            "PATH": os.environ["PATH"],
            "HOME": self.tmp.name,
            "TMPDIR": self.tmp.name,
            "CWK_API_URL": self.base,
            "CWK_DOWNLOAD_URL": self.base,
            "CWK_INSTALL_OS": os_name,
            "CWK_INSTALL_ARCH": arch,
            "CWK_INSTALL_DIR": str(self.dest),
            **env,
        }
        return subprocess.run(
            ["sh", str(SCRIPT), *args], check=False, env=environment, capture_output=True, text=True, timeout=60
        )

    def test_installs_the_latest_release_verified(self):
        publish(self.root, "v0.2.0")
        set_latest(self.root, "v0.2.0")
        result = self.install()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("release v0.2.0, platform linux-x86_64", result.stdout)
        self.assertIn("verified sha256", result.stdout)
        self.assertIn("runs: cwk 0.2.0 (fake)", result.stdout)
        installed = self.dest / "cwk"
        self.assertEqual(installed.read_bytes(), FAKE_CWK)
        self.assertTrue(os.access(installed, os.X_OK))
        self.assertEqual(sorted(p.name for p in self.dest.iterdir()), ["cwk"])

    def test_detects_os_and_arch(self):
        publish(self.root, "v0.2.0")
        set_latest(self.root, "v0.2.0")
        for os_name, arch, platform in (
            ("Darwin", "arm64", "macos-universal"),
            ("Darwin", "x86_64", "macos-universal"),
            ("Linux", "amd64", "linux-x86_64"),
        ):
            result = self.install("--dry-run", os_name=os_name, arch=arch)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn(f"platform {platform}", result.stdout)
        missing = self.install(arch="aarch64")
        self.assertNotEqual(missing.returncode, 0)
        self.assertIn("has no cwk-v0.2.0-linux-aarch64.tar.gz", missing.stderr)
        self.assertIn("cwk-v0.2.0-linux-x86_64.tar.gz", missing.stderr)
        windows = self.install(os_name="MINGW64_NT-10.0")
        self.assertNotEqual(windows.returncode, 0)
        self.assertIn("no Windows command-line build", windows.stderr)
        self.assertIn("no cwk build for Plan9", self.install(os_name="Plan9").stderr)
        self.assertNotEqual(self.install(os_name="Linux", arch="mips").returncode, 0)

    def test_checksum_mismatch_installs_nothing(self):
        publish(self.root, "v0.2.0", bad_sum=True)
        set_latest(self.root, "v0.2.0")
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("checksum mismatch", result.stderr)
        self.assertFalse(self.dest.exists())

    def test_version_pin(self):
        publish(self.root, "v0.1.0")
        publish(self.root, "v0.2.0")
        set_latest(self.root, "v0.2.0")
        for args, env in (((), {"CWK_VERSION": "v0.1.0"}), (("--version", "0.1.0"), {})):
            result = self.install(*args, **env)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("release v0.1.0", result.stdout)
            self.assertIn("/v0.1.0/cwk-v0.1.0-linux-x86_64.tar.gz", result.stdout)
        unknown = self.install("--version", "v9.0.0")
        self.assertIn("release v9.0.0 not found", unknown.stderr)
        self.assertIn("not a release tag", self.install("--version", "main").stderr)

    def test_dry_run_changes_nothing(self):
        publish(self.root, "v0.2.0")
        set_latest(self.root, "v0.2.0")
        for result in (self.install("--dry-run"), self.install(CWK_DRY_RUN="1")):
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("verified sha256", result.stdout)
            self.assertIn("dry run: would install", result.stdout)
        self.assertFalse(self.dest.exists())

    def test_no_release_yet(self):
        result = self.install()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("no cwk release has been published yet", result.stderr)
        self.assertIn("cargo install --locked --git", result.stderr)

    def test_https_only_and_usage(self):
        result = self.install(CWK_API_URL="http://example.com")
        self.assertIn("refusing a non-HTTPS address", result.stderr)
        self.assertNotEqual(self.install("--bogus").returncode, 0)
        self.assertIn("Usage:", self.install("--help").stdout)


if __name__ == "__main__":
    unittest.main()

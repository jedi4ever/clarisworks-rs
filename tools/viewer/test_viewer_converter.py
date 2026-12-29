"""Tests for viewer_converter: cwk runs, caching, invalidation, failures, timeouts."""

import os
import threading
import unittest

from fake_cwk import calls, make_tree
from viewer_converter import STEPS, Converter, step_arguments


class ConverterTest(unittest.TestCase):
    def setUp(self):
        self.handle, self.root, self.cwk, self.cache = make_tree()
        self.converter = Converter(self.cwk, self.cache, timeout=1.0, workers=2)

    def tearDown(self):
        self.handle.cleanup()

    def test_runs_once_then_serves_from_cache(self):
        document = self.root / "Alpha.cwk"
        self.assertIsNone(self.converter.cached(document, "info"))
        first = self.converter.run(document, "info")
        second = self.converter.run(document, "info")
        self.assertTrue(first.ok)
        self.assertIn(b"kind: WordProcessing", second.stdout)
        self.assertEqual(calls(self.cwk), ["info"])
        self.assertIsNotNone(self.converter.cached(document, "info"))

    def test_changed_document_or_rebuilt_cwk_runs_again(self):
        document = self.root / "Alpha.cwk"
        self.converter.run(document, "info")
        document.write_bytes(b"longer now")
        self.converter.run(document, "info")
        stat = self.cwk.stat()
        os.utime(self.cwk, ns=(stat.st_atime_ns, stat.st_mtime_ns + 10**9))
        self.converter.run(document, "info")
        self.assertEqual(calls(self.cwk), ["info", "info", "info"])

    def test_output_files_are_kept(self):
        result = self.converter.run(self.root / "Alpha.cwk", "images")
        self.assertEqual(result.files(), ["doc-eps-1.eps", "doc-preview.png"])
        self.assertIn("one picture kept as PICT", result.stderr)
        self.assertEqual(self.converter.run(self.root / "Alpha.cwk", "pdf").files(), ["document.pdf"])

    def test_failure_keeps_exit_code_and_stderr(self):
        result = self.converter.run(self.root / "letters/1999/broken.cwk", "text-auto")
        self.assertEqual(result.code, 2)
        self.assertIn("not a ClarisWorks document", result.stderr)

    def test_timeout_is_reported_and_not_cached(self):
        slow = self.root / "slow.cwk"
        slow.write_bytes(b"x")
        result = self.converter.run(slow, "info")
        self.assertEqual(result.code, -1)
        self.assertIn("timed out", result.stderr)
        self.assertIsNone(self.converter.cached(slow, "info"))

    def test_concurrent_requests_run_cwk_once(self):
        document = self.root / "Alpha.cwk"
        threads = [threading.Thread(target=self.converter.run, args=(document, "json")) for _ in range(6)]
        for thread in threads:
            thread.start()
        for thread in threads:
            thread.join()
        self.assertEqual(calls(self.cwk), ["json"])

    def test_unknown_step_is_refused(self):
        with self.assertRaises(ValueError):
            self.converter.run(self.root / "Alpha.cwk", "rm")

    def test_cache_is_private(self):
        self.converter.run(self.root / "Alpha.cwk", "info")
        directory = self.converter.document_dir(self.root / "Alpha.cwk")
        self.assertEqual(directory.stat().st_mode & 0o077, 0)

    def test_arguments_per_step(self):
        out = self.root
        self.assertEqual(step_arguments("text-mac-roman", out / "d", out)[:3], ["text", "--encoding", "mac-roman"])
        self.assertEqual(step_arguments("tables", out / "d", out)[:2], ["table", "--out"])
        self.assertEqual(step_arguments("pdf", out / "d", out)[2], str(out / "document.pdf"))
        self.assertIn("text-shift-jis", STEPS)


if __name__ == "__main__":
    unittest.main()

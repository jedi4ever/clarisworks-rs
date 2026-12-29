"""Tests for the viewer pages and HTML helpers: everything from a file is escaped."""

import unittest
from pathlib import Path

from viewer_converter import RunResult
from viewer_file_page import FileView, file_page, step_for
from viewer_html import csv_table, esc, href
from viewer_index import build_tree, count_files, index_page, summary_label


class HtmlTest(unittest.TestCase):
    def test_escape_and_links(self):
        self.assertEqual(esc('<a href="x">&'), "&lt;a href=&quot;x&quot;&gt;&amp;")
        self.assertEqual(href("/file", p="a b/<c>.cwk", q=""), "/file?p=a+b%2F%3Cc%3E.cwk")

    def test_csv_table_escapes_and_caps(self):
        table = csv_table("<i>x</i>,2\n3,4\n5,6\n", max_rows=2)
        self.assertIn("<td>&lt;i&gt;x&lt;/i&gt;</td>", table)
        self.assertNotIn("<td>5</td>", table)
        self.assertIn("First 2 rows", table)


class IndexTest(unittest.TestCase):
    def test_summary_label(self):
        self.assertEqual(summary_label(b"generation: AppleWorks6 (byte 6)\nkind: Drawing\n"), "AppleWorks6 · Drawing")
        self.assertEqual(summary_label(b"nothing"), "")

    def test_tree_counts_nested_files(self):
        tree = build_tree(["a.cwk", "x/b.cwk", "x/y/c.cwk"])
        self.assertEqual(count_files(tree), 3)
        self.assertEqual(count_files(tree["folders"]["x"]), 2)

    def test_index_escapes_names(self):
        html = index_page(["x/<b>.cwk"], 3, "<q>", {"x/<b>.cwk": "AppleWorks6"}).decode()
        self.assertIn("&lt;b&gt;.cwk", html)
        self.assertNotIn("<b>.cwk", html)
        self.assertIn('value="&lt;q&gt;"', html)
        self.assertIn("1 of 3 documents", html)


class FilePageTest(unittest.TestCase):
    def view(self, tab: str, result: RunResult) -> str:
        return file_page(FileView("d/<x>.cwk", tab, "", "auto", None, "d/n.cwk", result)).decode()

    def test_failure_shows_exit_code_and_stderr(self):
        html = self.view("info", RunResult(2, b"", "cwk: <bad>", None))
        self.assertIn("exit code 2", html)
        self.assertIn("cwk: &lt;bad&gt;", html)

    def test_text_is_escaped(self):
        html = self.view("text", RunResult(0, b"<script>alert(1)</script>", "", None))
        self.assertNotIn("<script>", html)
        self.assertIn("&lt;script&gt;", html)
        self.assertIn('<option value="shift-jis">', html)

    def test_steps_and_navigation(self):
        self.assertEqual(step_for("text", "mac-roman"), "text-mac-roman")
        self.assertEqual(step_for("pictures", "auto"), "images")
        html = self.view("info", RunResult(0, b"", "", Path("/nonexistent")))
        self.assertIn("next →", html)
        self.assertIn("/json?p=d%2F%3Cx%3E.cwk", html)


if __name__ == "__main__":
    unittest.main()

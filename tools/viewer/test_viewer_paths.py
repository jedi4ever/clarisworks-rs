"""Tests for viewer_paths: nothing outside the root is ever reachable."""

import unittest

from fake_cwk import make_tree
from viewer_paths import list_documents, matches, neighbours, resolve_inside


class ResolveInsideTest(unittest.TestCase):
    def setUp(self):
        self.handle, self.root, _, _ = make_tree()

    def tearDown(self):
        self.handle.cleanup()

    def test_document_inside_root_resolves(self):
        self.assertEqual(resolve_inside(self.root, "Alpha.cwk"), self.root / "Alpha.cwk")
        self.assertIsNotNone(resolve_inside(self.root, "letters/Brief <één>.cwk"))

    def test_traversal_and_odd_paths_are_refused(self):
        for bad in ("", "../secret.cwk", "letters/../Alpha.cwk", "/etc/passwd", "./Alpha.cwk", "letters//x", "a\x00b"):
            self.assertIsNone(resolve_inside(self.root, bad), bad)

    def test_symlink_leaving_root_is_refused(self):
        self.assertIsNone(resolve_inside(self.root, "escape.cwk"))

    def test_folders_are_not_files(self):
        self.assertIsNone(resolve_inside(self.root, "letters"))


class ListDocumentsTest(unittest.TestCase):
    def test_lists_documents_only_sorted(self):
        handle, root, _, _ = make_tree()
        with handle:
            self.assertEqual(
                list_documents(root),
                ["Alpha.cwk", "letters/1999/broken.cwk", "letters/Brief <één>.cwk"],
            )

    def test_matches_every_word(self):
        self.assertTrue(matches("letters/Brief.cwk", "brief LETTERS"))
        self.assertFalse(matches("letters/Brief.cwk", "brief 1999"))
        self.assertTrue(matches("x.cwk", ""))

    def test_neighbours(self):
        documents = ["a", "b", "c"]
        self.assertEqual(neighbours(documents, "a"), (None, "b"))
        self.assertEqual(neighbours(documents, "b"), ("a", "c"))
        self.assertEqual(neighbours(documents, "c"), ("b", None))
        self.assertEqual(neighbours(documents, "z"), (None, None))


if __name__ == "__main__":
    unittest.main()

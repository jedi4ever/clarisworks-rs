"""Tests for word_misses.py (run: python3 -m unittest test_word_misses)."""

import collections
import unittest

from word_misses import cause_of, part_of


class PartOfTest(unittest.TestCase):
    def test_start_or_end_of_a_longer_word(self) -> None:
        self.assertTrue(part_of("self", "selfcontained"))
        self.assertTrue(part_of("contained", "selfcontained"))
        self.assertFalse(part_of("a", "data"), "one letter")
        self.assertFalse(part_of("at", "data"), "inside")
        self.assertFalse(part_of("data", "data"), "same word")


class CauseTest(unittest.TestCase):
    def context(self, page: list[str], near: list[str]) -> dict:
        return {
            "joined": {a + b for a, b in zip(page, page[1:], strict=False)},
            "page": set(page),
            "near": collections.Counter(near),
            "all": collections.Counter(page + near),
        }

    def test_a_word_inside_another_is_not_a_split(self) -> None:
        ctx = self.context(["data", "self", "contained"], ["a"])
        cause = cause_of("a", collections.Counter(), collections.Counter(), ctx)
        self.assertEqual(cause, "same page, inside a longer word")
        other = self.context(["data"], ["zz"])
        near = cause_of("zz", collections.Counter(), collections.Counter(), other)
        self.assertEqual(near, "on the neighbour page (page break)")
        joined = cause_of("selfcontained", collections.Counter(), collections.Counter(), ctx)
        self.assertEqual(joined, "same page, split differently")


if __name__ == "__main__":
    unittest.main()

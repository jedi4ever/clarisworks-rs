"""Tests for line_breaks.py: differing breaks found from word positions alone."""

import unittest

from line_breaks import our_line_ids, page_breaks, spread

SIZE = 10.0


def aw_line(words: list[str], y: float, x: float = 72.0, gap: float = 3.0, width: float = 20.0) -> list[tuple]:
    """AppleWorks words (text, x0, baseline, x1, font, size) laid along one line."""
    out = []
    for word in words:
        out.append((word, x, y, x + width, "Times", SIZE))
        x += width + gap
    return out


def our_line(words: list[str], y: float, x: float = 72.0, width: float = 20.0) -> list[tuple]:
    """Our words (text, x0, baseline, x1) along one line."""
    out = []
    for word in words:
        out.append((word, x, y, x + width))
        x += width + 3.0
    return out


class LineBreaksTest(unittest.TestCase):
    def test_same_breaks_give_nothing(self) -> None:
        aw = aw_line(["a", "b"], 100) + aw_line(["c", "d"], 112)
        ours = our_line(["a", "b"], 100) + our_line(["c", "d"], 112)
        self.assertEqual(page_breaks(aw, ours), [])

    def test_later_break_with_narrower_widths(self) -> None:
        aw = aw_line(["a", "b"], 100) + aw_line(["c", "d"], 112)
        ours = our_line(["a", "b", "c"], 100, width=15.0) + our_line(["d"], 112)
        (rec,) = page_breaks(aw, ours)
        self.assertEqual((rec["dir"], rec["fault"]), ("later", "widths"))
        self.assertLess(rec["width"], -0.5)

    def test_earlier_break_with_equal_widths_is_a_rule(self) -> None:
        aw = aw_line(["a", "b", "c"], 100) + aw_line(["d"], 112)
        ours = our_line(["a", "b"], 100) + our_line(["c", "d"], 112)
        (rec,) = page_breaks(aw, ours)
        self.assertEqual((rec["dir"], rec["fault"]), ("earlier", "rule"))

    def test_line_ids_follow_baselines(self) -> None:
        self.assertEqual(our_line_ids(our_line(["a", "b"], 100) + our_line(["c"], 112)), [0, 0, 1])

    def test_spread_tells_justified_and_tab(self) -> None:
        justified = aw_line(["a", "b", "c"], 100, gap=6.0)
        self.assertEqual(spread(justified, [0, 1, 2]), (True, False))
        tabbed = aw_line(["a"], 100) + aw_line(["b"], 100, x=150.0)
        self.assertEqual(spread(tabbed, [0, 1]), (False, True))


if __name__ == "__main__":
    unittest.main()

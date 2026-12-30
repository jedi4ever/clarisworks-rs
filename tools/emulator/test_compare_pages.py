"""Tests for compare_pages: orientation (landscape pages LaserWriter 8 prints turned), word order."""

import unittest
from pathlib import Path

from compare_pages import orientation, pdftotext_command

A4_PORTRAIT = (1240, 1754)  # 595 x 842 pt at 150 dpi
A4_LANDSCAPE = (1754, 1240)
LETTER = (1275, 1650)  # 612 x 792 pt


class OrientationTest(unittest.TestCase):
    def test_same_orientation_same_size(self) -> None:
        self.assertEqual(orientation(A4_PORTRAIT, A4_PORTRAIT), (False, True))

    def test_landscape_printed_turned(self) -> None:
        self.assertEqual(orientation(A4_PORTRAIT, A4_LANDSCAPE), (True, True))

    def test_rounding_does_not_break_the_turn(self) -> None:
        # pdftoppm and ghostscript can round a 842 pt side to different pixel counts.
        self.assertEqual(orientation((1240, 1754), (1755, 1241)), (True, True))

    def test_letter_versus_a4_is_a_size_difference(self) -> None:
        self.assertEqual(orientation(LETTER, A4_PORTRAIT), (False, False))

    def test_turned_letter_versus_a4_landscape(self) -> None:
        self.assertEqual(orientation(LETTER, A4_LANDSCAPE), (True, False))

    def test_square_page_is_never_turned(self) -> None:
        self.assertEqual(orientation((1000, 1000), (1000, 1000)), (False, True))


class OurWordsTest(unittest.TestCase):
    def test_our_words_come_in_drawing_order_like_txtwrite(self) -> None:
        command = pdftotext_command(Path("ours.pdf"), 3)
        self.assertIn("-raw", command)
        self.assertEqual(command[-4:], ["-l", "3", "ours.pdf", "-"])


if __name__ == "__main__":
    unittest.main()

"""Tests for compare_pages: orientation (landscape pages LaserWriter 8 prints turned), word order."""

import unittest
from pathlib import Path

from aw_words import aw_page_words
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


class AppleWorksWordsTest(unittest.TestCase):
    def test_a_word_drawn_again_at_the_same_place_counts_once(self) -> None:
        # AppleWorks draws spilling cell text once per cell it covers, each copy clipped to
        # that cell: txtwrite lists every copy at the same place.
        rows = [
            "The\t71.0\t70.0\t87.0\tTimes-Roman\t12",
            "Budget\t90.0\t70.0\t120.0\tTimes-Roman\t12",
            "The\t71.0\t70.0\t87.0\tTimes-Roman\t12",
            "Budget\t90.0\t70.0\t120.0\tTimes-Roman\t12",
            "The\t71.0\t84.0\t87.0\tTimes-Roman\t12",
        ]
        self.assertEqual(aw_page_words(rows), ["The", "Budget", "The"])

    def test_a_word_wholly_off_the_page_is_not_printed(self) -> None:
        # Spreadsheet text continued from the previous page's columns starts left of the
        # page; txtwrite lists its words at negative x, pdftotext drops ours there.
        rows = [
            "Marketing\t-360.0\t70.0\t-311.0\tTimes-Roman\t12",
            "Catalogs,\t-8.0\t70.0\t36.0\tTimes-Roman\t12",
            "Mail,\t71.0\t70.0\t96.0\tTimes-Roman\t12",
            "Past\t700.0\t70.0\t720.0\tTimes-Roman\t12",
        ]
        self.assertEqual(aw_page_words(rows, (612.0, 792.0)), ["Catalogs,", "Mail,"])

    def test_a_scaled_page_keeps_words_past_its_size(self) -> None:
        # Reduce or Enlarge: txtwrite gives the unscaled layout, far past the paper.
        rows = [
            "could.\t300.0\t7195.0\t329.0\tTimes-Roman\t12",
            "wide\t700.0\t70.0\t720.0\tTimes-Roman\t12",
            "left\t-50.0\t70.0\t-20.0\tTimes-Roman\t12",
        ]
        self.assertEqual(aw_page_words(rows, (612.0, 792.0)), ["could.", "wide"])

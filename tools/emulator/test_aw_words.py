"""Tests for aw_words.print_area: scaled prints and the printable area's bottom, from the PostScript."""

import unittest

from aw_words import aw_page_words, print_area

HEAD = "/PageSize [612 792] put\r%ADO_ImageableArea: 12 12 600 780\r"


def page_setup(width: str, height: str) -> str:
    """The start of a page as LaserWriter 8 writes it: the page clip, then the text area clip."""
    return f"%%EndPageSetup\rgS 0 0 {width} {height} rC\r24 24 540 720 rC\r"


class PrintAreaTest(unittest.TestCase):
    def test_unscaled_page_ends_at_the_imageable_area(self) -> None:
        # Newsletter 1: Letter, imageable 12 12 600 780 (bottom-up), page clip 588 x 768.
        self.assertEqual(print_area(HEAD + page_setup("588", "768")), (False, 780.0))

    def test_a_clip_larger_than_the_sheet_is_a_scaled_print(self) -> None:
        # alice_37%: the page laid out on 1557 x 1984 points, printed onto Letter.
        self.assertEqual(print_area(HEAD + page_setup("1557", "1984")), (True, 780.0))

    def test_a_landscape_clip_on_portrait_media_is_not_scaled(self) -> None:
        # alice_landscape: 734 x 576 on Letter, imageable area given turned.
        head = "/PageSize [612 792] put\r%ADO_ImageableArea: 12 12 780 600\r"
        self.assertEqual(print_area(head + page_setup("734", "576")), (False, 792.0))

    def test_without_a_page_clip_there_is_no_area(self) -> None:
        self.assertIsNone(print_area(HEAD))


class PrintedWordsBelowTheAreaTest(unittest.TestCase):
    ROWS = [
        "Flight\t37.0\t74.0\t80.0\tHelvetica\t10",
        "last\t49.0\t779.0\t60.0\tHelvetica\t9",
        "Ut\t70.0\t1314.0\t79.0\tHelvetica\t9",
        "wisi\t82.0\t790.0\t98.0\tHelvetica\t9",
    ]

    def test_a_word_wholly_below_the_printable_area_does_not_print(self) -> None:
        # Chain overflow AppleWorks draws below the page edge (Newsletter 1): clipped away.
        words = aw_page_words(self.ROWS, (612.0, 792.0), (False, 780.0))
        self.assertEqual(words, ["Flight", "last"])

    def test_a_scaled_print_keeps_its_unscaled_layout(self) -> None:
        words = aw_page_words(self.ROWS, (612.0, 792.0), (True, 780.0))
        self.assertEqual(words, ["Flight", "last", "Ut", "wisi"])


if __name__ == "__main__":
    unittest.main()

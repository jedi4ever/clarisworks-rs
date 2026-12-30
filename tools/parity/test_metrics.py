"""Tests of the writer-parity page metrics (run: python3 -m unittest test_metrics)."""

import unittest

from metrics import page_metrics, same_size
from PIL import Image, ImageDraw


def page(size=(200, 260), boxes=()) -> Image.Image:
    image = Image.new("RGB", size, "white")
    draw = ImageDraw.Draw(image)
    for box in boxes:
        draw.rectangle(box, fill="black")
    return image


class PageMetricsTest(unittest.TestCase):
    def test_identical_pages_score_zero_with_equal_ink(self):
        first = page(boxes=[(10, 10, 100, 40)])
        result = page_metrics(first, first.copy())
        self.assertEqual((result["layout"], result["fine"], result["ink"]), (0.0, 0.0, 1.0))
        self.assertTrue(result["size_match"])

    def test_a_missing_box_draws_less_ink_and_differs(self):
        pdf = page(boxes=[(10, 10, 100, 40), (10, 200, 190, 250)])
        other = page(boxes=[(10, 10, 100, 40)])
        result = page_metrics(pdf, other)
        self.assertLess(result["ink"], 0.5)
        self.assertGreater(result["fine"], 0.3)

    def test_blank_pages_match_and_a_blank_other_page_is_far_off(self):
        self.assertEqual(page_metrics(page(), page())["fine"], 0.0)
        self.assertEqual(page_metrics(page(), page(boxes=[(0, 0, 5, 5)]))["ink"], 99.0)

    def test_a_shifted_line_shows_in_fine_more_than_in_layout(self):
        pdf, other = page(boxes=[(10, 100, 190, 102)]), page(boxes=[(10, 104, 190, 106)])
        result = page_metrics(pdf, other)
        self.assertGreater(result["fine"], result["layout"])

    def test_sizes_within_two_percent_match_and_others_are_resized(self):
        self.assertTrue(same_size((100, 200), (101, 198)))
        self.assertFalse(same_size((100, 200), (50, 100)))
        result = page_metrics(page(boxes=[(0, 0, 99, 129)]), page((100, 130), [(0, 0, 49, 64)]))
        self.assertFalse(result["size_match"])
        self.assertLess(result["fine"], 0.05)

    def test_posters_are_scored_shrunk(self):
        big = page((4100, 300), [(0, 0, 2000, 299)])
        self.assertEqual(page_metrics(big, big.copy())["fine"], 0.0)


if __name__ == "__main__":
    unittest.main()

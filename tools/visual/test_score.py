"""Unit tests for score.py on synthetic images (run: python3 -m unittest test_score)."""

import unittest

try:
    import score
    from PIL import Image, ImageDraw
except ImportError:  # numpy/Pillow missing: the Docker image has them
    score = None


def page(size=(200, 260), shapes=(), scale=1.0, offset=(0, 0)):
    """White page with filled rectangles ((x0, y0, x1, y1), colour), scaled and shifted."""
    image = Image.new("RGB", size, "white")
    draw = ImageDraw.Draw(image)
    for (x0, y0, x1, y1), colour in shapes:
        dx, dy = offset
        draw.rectangle((x0 * scale + dx, y0 * scale + dy, x1 * scale + dx, y1 * scale + dy), fill=colour)
    return image


TEXT = [((20, 20 + 12 * i, 160 - 10 * (i % 3), 26 + 12 * i), "black") for i in range(12)]
BOX = [((30, 180, 150, 240), (220, 40, 40))]


@unittest.skipIf(score is None, "needs numpy and Pillow")
class ScoreTest(unittest.TestCase):
    def test_identical_pages_match(self):
        result = score.score_pair(page(shapes=TEXT + BOX), page(shapes=TEXT + BOX))
        self.assertEqual(result["layout"], 0.0)
        self.assertEqual(result["aspect"], 0.0)
        self.assertEqual(result["ink_preview"], result["ink_ours"])

    def test_scale_and_window_offset_do_not_matter(self):
        preview = page(size=(128, 128), shapes=TEXT + BOX, scale=0.45, offset=(15, 8))
        result = score.score_pair(preview, page(shapes=TEXT + BOX))
        self.assertLess(result["layout"], 0.12)
        self.assertLess(result["aspect"], 0.05)
        self.assertAlmostEqual(result["colour_preview"], result["colour_ours"], delta=0.03)

    def test_missing_coloured_shape_shows_in_colour_and_layout(self):
        result = score.score_pair(page(shapes=TEXT + BOX), page(shapes=TEXT))
        self.assertGreater(result["colour_preview"], 0.1)
        self.assertEqual(result["colour_ours"], 0.0)
        self.assertGreater(result["layout"], 0.3)

    def test_solid_black_picture_raises_ink(self):
        grey = [((30, 180, 150, 240), (200, 200, 200))]
        black = [((30, 180, 150, 240), (0, 0, 0))]
        result = score.score_pair(page(shapes=TEXT + grey), page(shapes=TEXT + black))
        self.assertGreater(result["ink_ours"], result["ink_preview"] + 0.1)

    def test_blank_ours_is_a_full_layout_miss(self):
        result = score.score_pair(page(shapes=TEXT), page())
        self.assertEqual(result["layout"], 1.0)
        self.assertEqual(result["ink_ours"], 0.0)

    def test_both_blank_match(self):
        result = score.score_pair(page(), page())
        self.assertEqual(result["layout"], 0.0)

    def test_transparent_preview_counts_as_white(self):
        clear = Image.new("RGBA", (128, 128), (0, 0, 0, 0))
        result = score.score_pair(clear, page())
        self.assertEqual(result["ink_preview"], 0.0)

    def test_orientation_and_clipping_flags(self):
        wide = page(size=(260, 200), shapes=[((10, 10, 250, 60), "black")])
        clipped = page(size=(128, 128), shapes=[((10, 10, 127, 40), "black")])
        result = score.score_pair(clipped, wide)
        self.assertTrue(result["ours_landscape"])
        self.assertTrue(result["clipped"])
        self.assertLess(result["narrower"], 0)  # ours is the wider box


if __name__ == "__main__":
    unittest.main()

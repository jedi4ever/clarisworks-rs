"""Tests for ps_clips: words a clip hides inside the page, from LaserWriter 8's PostScript."""

import unittest

from aw_words import aw_page_words
from ps_clips import page_bodies, page_offset, text_moves, visible_rows

# Newsletter 1's shape: the page clip, then a frame's clip; its last line runs on below it.
BODY = (
    b"%%EndPageSetup\rgS 0 0 588 768 rC\rgR\rgS 394 143 170 385 rC\r"
    b"400 500 :M\rf1 sf\r.1 .01(kept here)J\r400 540 :M\r.1 .01(hidden below)J\rgR\r"
    b"60 600 :M\r(after the frame)S\rendp\rshowpage\r"
)
HEAD = b"/PageSize [612 792] put\r%ADO_ImageableArea: 12 12 600 780\r"


def row(text: str, x0: float, y: float, size: float = 10.0) -> str:
    """A words.tsv row: text, x0, baseline, x1, font, size."""
    return f"{text}\t{x0}\t{y}\t{x0 + 6 * len(text)}\tTimes-Roman\t{size}"


class PsClipsTest(unittest.TestCase):
    def test_moves_carry_the_clip_they_were_drawn_under(self) -> None:
        moves = text_moves(page_bodies(HEAD + BODY)[0])
        self.assertEqual(moves[0], (400.0, 500.0, (394.0, 143.0, 564.0, 528.0)))
        self.assertEqual(moves[2], (60.0, 600.0, None))

    def test_offset_is_the_imageable_corner(self) -> None:
        self.assertEqual(page_offset((HEAD + BODY).decode()), (12.0, 12.0))

    def test_a_line_below_its_frame_clip_is_hidden(self) -> None:
        rows = [row("kept", 412, 512), row("here", 440, 512), row("hidden", 412, 552), row("after", 72, 612)]
        visible = visible_rows(rows, page_bodies(HEAD + BODY)[0], (12.0, 12.0))
        self.assertEqual(visible, [True, True, False, True])
        self.assertEqual(aw_page_words(rows, (612.0, 792.0), None, visible), ["kept", "here", "after"])

    def test_each_copy_of_spilled_cell_text_shows_in_its_own_cell(self) -> None:
        cells = b"".join(b"gS %d 0 60 20 rC\r10 15 :M\r(Market Size)S\rgR\r" % x for x in (0, 60))
        body = page_bodies(HEAD + b"%%EndPageSetup\r" + cells + b"showpage")[0]
        rows = [row("Market", 22, 27), row("Size", 70, 27)] * 2
        self.assertEqual(visible_rows(rows, body, (12.0, 12.0)), [True, False, False, True])

    def test_rows_that_match_no_move_are_not_judged(self) -> None:
        body = page_bodies(HEAD + BODY)[0]
        self.assertIsNone(visible_rows([row("elsewhere", 5, 5)], body, (12.0, 12.0)))


if __name__ == "__main__":
    unittest.main()

"""Tests for words.page_words (txtwrite spans to words)."""

import unittest

from words import page_words


def span(x0: float, text: str, font: str = "Times-Roman", size: float = 10.0, advance: float = 5.0) -> str:
    """One txtwrite span with a glyph box every `advance` points from x0 on baseline 100."""
    chars = "".join(
        f'<char bbox="{x0 + i * advance:g} 100 {x0 + (i + 1) * advance:g} 90" c="{c}"/>' for i, c in enumerate(text)
    )
    return f'<span bbox="{x0:g} 100 {x0 + len(text) * advance:g} 90" font="{font}" size="{size:g}">{chars}</span>'


class PageWordsTest(unittest.TestCase):
    def test_spaces_split_words(self) -> None:
        self.assertEqual([w[0] for w in page_words(span(0, "ab cd"))], ["ab", "cd"])

    def test_a_word_continues_across_a_touching_span(self) -> None:
        # AppleWorks starts a new show (txtwrite span) for a comma in another font face.
        text = span(0, "word") + span(20, ",", font="Times-Bold") + span(40, "next")
        self.assertEqual([w[0] for w in page_words(text)], ["word,", "next"])

    def test_a_span_after_a_space_starts_a_word(self) -> None:
        text = span(0, "word ") + span(25, "next")
        self.assertEqual([w[0] for w in page_words(text)], ["word", "next"])


if __name__ == "__main__":
    unittest.main()

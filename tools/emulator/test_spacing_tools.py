"""Tests for the synthetic line-spacing documents' tools: specs, printed lines, the rule."""

import tempfile
import unittest
from pathlib import Path

import spacing_fit
import spacing_lines
import spacing_specs


class SpecTest(unittest.TestCase):
    def test_specs_round_trip_with_markers(self):
        plan = spacing_specs.spacing_plan(12)
        text = spacing_specs.spec_text("Arial", 12, plan, 3.6)
        font, size, paragraphs = spacing_specs.parse_spec(text)
        self.assertEqual((font, size, len(paragraphs)), ("Arial", 12, len(plan)))
        self.assertTrue(paragraphs[1][10].startswith("q2 "))
        self.assertEqual(paragraphs[1][:2], ["1.5", "Line"])
        self.assertEqual(paragraphs[10][8:10], ["4", "24"], "a word twice the size")
        self.assertTrue(text.isascii())


class LinesTest(unittest.TestCase):
    def test_markers_start_paragraphs_and_steps_stay_on_a_page(self):
        with tempfile.TemporaryDirectory() as tmp:
            doc = Path(tmp)
            rows = [("q1", 83), ("ab", 97), ("q2", 111), ("cd", 130)]
            tsv = "".join(f"{w}\t72.0\t{y}.0\t90.0\tArialMT\t12\n" for w, y in rows)
            (doc / "page-001.words.tsv").write_text(tsv)
            (doc / "page-002.words.tsv").write_text("ef\t72.0\t83.0\t90.0\tArialMT\t24\n")
            lines = spacing_lines.document_lines(doc)
        self.assertEqual([(r["paragraph"], r["line"]) for r in lines], [(1, 0), (1, 1), (2, 0), (2, 1), (2, 2)])
        self.assertEqual([r["step"] for r in lines], ["", "14", "14", "19", ""])
        self.assertEqual([r["last"] for r in lines], [0, 1, 0, 0, 1])
        self.assertEqual(lines[-1]["tallest"], 24.0)


class RuleTest(unittest.TestCase):
    def test_proportional_extra_below_and_fixed_three_quarters_above(self):
        row = {"spacing": "1.5", "unit": "Line"}
        self.assertEqual(spacing_fit.above_below(row, 14, 11), (11, 8))  # Arial 12: 19 apart
        self.assertEqual(spacing_fit.predicted_inner(row, 14, 11), 19)
        fixed = {"spacing": "7", "unit": "Pt"}
        self.assertEqual(spacing_fit.above_below(fixed, 14, 11), (5, 2))
        self.assertEqual(spacing_fit.predicted_inner({"spacing": "0.5", "unit": "Inch"}, 14, 11), 36)

    def test_space_in_lines_is_sixteen_points_each(self):
        self.assertEqual(spacing_fit.space({"after": "1", "aunit": "Line"}, "after"), 16)
        self.assertEqual(spacing_fit.space({"before": "6", "bunit": "Pt"}, "before"), 6)


if __name__ == "__main__":
    unittest.main()

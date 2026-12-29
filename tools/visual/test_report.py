"""Unit tests for report.py and symptoms.py on synthetic score records (stdlib only)."""

import unittest

import report
import symptoms


def record(**changes):
    base = {
        "id": "x.cwk",
        "status": "scored",
        "pages": 1,
        "ink_preview": 0.10,
        "ink_ours": 0.09,
        "colour_preview": 0.0,
        "colour_ours": 0.0,
        "layout": 0.2,
        "aspect": 0.05,
        "shapes": 0,
    }
    return {**base, **changes}


class SymptomTest(unittest.TestCase):
    def test_close_pair_matches(self):
        self.assertEqual(symptoms.symptom(record()), "match")
        self.assertTrue(report.is_match(record()))

    def test_blank_page_one(self):
        self.assertEqual(symptoms.symptom(record(ink_ours=0.0, layout=1.0)), "page-1-blank")

    def test_black_picture(self):
        self.assertEqual(symptoms.symptom(record(ink_ours=0.9, colour_preview=0.3)), "picture-black")

    def test_pictures_stacked_in_one_column(self):
        grid = record(ink_ours=0.6, colour_preview=0.4, colour_ours=0.3, aspect=2.0, narrower=2.0)
        self.assertEqual(symptoms.symptom(grid), "pictures-stacked")
        self.assertEqual(symptoms.symptom({**grid, "narrower": -2.0}), "picture-black")

    def test_chart_without_its_shapes(self):
        chart = record(ink_ours=0.02, colour_preview=0.4, layout=0.8, aspect=0.9, shapes=40)
        self.assertEqual(symptoms.symptom(chart), "chart-graphics-missing")
        self.assertEqual(symptoms.symptom({**chart, "layout": 0.3}), "colour-missing")

    def test_text_flow(self):
        self.assertEqual(symptoms.symptom(record(layout=0.6)), "text-flow")

    def test_multi_page_is_only_a_hint(self):
        self.assertIn("multi-page", report.flags(record(pages=3)))
        self.assertTrue(report.is_match(record(pages=3)))

    def test_summary_line_counts(self):
        line = report.summary_line([record(), record(layout=0.6), record(ink_preview=0.0)])
        self.assertTrue(line.startswith("visual score: 1/2 match (50.0%)"), line)

    def test_table_orders_by_size(self):
        rows = symptoms.table([record(id="a"), record(id="b"), record(id="c", layout=0.6)])
        self.assertEqual(rows[0][:2], ("match", 2))
        self.assertEqual(rows[1][:3], ("text-flow", 1, ["c"]))


if __name__ == "__main__":
    unittest.main()

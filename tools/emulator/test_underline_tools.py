"""Tests for the synthetic underline documents' tools: specs and printed steps (ADR 0070)."""

import unittest

import underline_lines
import underline_specs


class SpecTest(unittest.TestCase):
    def test_fourteen_marked_paragraphs_and_their_faces(self):
        lines = underline_specs.spec_lines("Arial", 12, underline_specs.STYLES)
        self.assertEqual(lines[0], "H\tArial\t12")
        paragraphs = [line for line in lines if line.startswith("P\t")]
        self.assertEqual(len(paragraphs), 14)
        self.assertTrue(paragraphs[2].startswith("P\t1\tq3 "))
        self.assertIn("S\t5\t2\tunderline", lines)
        self.assertLess(len("\r".join(p.split("\t")[2] for p in paragraphs)), 250, "one AppleScript string")
        combos = underline_specs.spec_lines("Times", 9, underline_specs.COMBOS)
        self.assertIn("S\t11\t0\tunderline, outline, shadow", combos)


class StepsTest(unittest.TestCase):
    def test_marker_baselines_from_the_postscript_moves(self):
        page = b"%%EndPageSetup\r39 94 :M\rf1 sf\r(q1 ab cd)S\r39 109 :M\r-.02(q2 ef)A\r39 125 :M\r(q3 gh)S\r"
        self.assertEqual(underline_lines.marker_baselines(page + b"%%PageTrailer"), {1: 94.0, 2: 109.0, 3: 125.0})


if __name__ == "__main__":
    unittest.main()

"""Tests for the synthetic metrics documents' tools: specs, advance extraction, table packing."""

import tempfile
import unittest
from pathlib import Path

import glyph_advances
import metrics_specs
import metrics_table


class SpecTest(unittest.TestCase):
    def test_names_round_trip_and_lines_fit(self):
        name = metrics_specs.spec_name("Times New Roman", 12, "bolditalic")
        self.assertEqual(name, "Times-New-Roman_12_bolditalic")
        self.assertEqual(metrics_specs.parse_name(name), ("Times New Roman", 12, "bolditalic"))
        self.assertEqual(metrics_specs.sizes_of("6-8,12"), [6, 7, 8, 12])
        for size in (6, 12, 36, 72):
            count = metrics_specs.repeat_count(size)
            self.assertTrue(count >= 4 and (count + 2) * size <= 440 or count == 4, size)
        # Geneva from 24 points on has glyphs up to 1.4 em wide: fewer repeats, the old count below.
        self.assertEqual(metrics_specs.repeat_count(36, "Geneva"), 6)
        self.assertEqual(metrics_specs.repeat_count(24, "Geneva"), 11)
        self.assertEqual(metrics_specs.repeat_count(18, "Geneva"), metrics_specs.repeat_count(18))


class AdvanceTest(unittest.TestCase):
    def test_advances_from_line_widths(self):
        # n = 4: "I" line 6 x 3 pt; space line 2 x 3 + 4 x 2.5; "!" line 2 x 3 + 4 x 4.
        adv = glyph_advances.advances([18.0, 16.0, 22.0], 4)
        self.assertEqual(adv[0x49], 3.0)
        self.assertEqual(adv[0x20], 2.5)
        self.assertEqual(adv[0x21], 4.0)

    def test_lines_steps_and_taller_lines(self):
        text = "".join(f'<char bbox="{x} {y} {x + 3} {y}" c="I"/>' for y in (83, 98, 113, 129) for x in (72, 75))
        lines, ys = glyph_advances.page_lines(text)
        self.assertEqual(ys, [83.0, 98.0, 113.0, 129.0])
        self.assertEqual(lines[0][-1][2] - lines[0][0][1], 6.0)
        self.assertEqual(glyph_advances.line_step([ys]), (15.0, 2))
        # The fourth line (code 0x22, after the "I", space and "!" lines) is a point taller.
        self.assertEqual(glyph_advances.taller([ys], 15.0), [(0x22, 16.0)])

    def test_out_of_order_lines(self):
        texts = ["IIIIII", "I    I", "I!!!!I", 'I""""I', "I$$$$I"]
        self.assertEqual(glyph_advances.out_of_order(texts), 1)


class TableTest(unittest.TestCase):
    def test_pack_and_dump(self):
        with tempfile.TemporaryDirectory() as tmp:
            tsv = Path(tmp) / "m.tsv"
            rows = ["Arial\t12\tbold\tline\t14\t220\t83\t226\t3"]
            rows += [f"Arial\t12\tbold\tadv\t{code}\t{7.04 if code == 0x61 else 8.0}" for code in range(0x20, 0x100)]
            rows += ["Arial\t13\tplain\tline\t15\t10\t84\t200\t0"]  # incomplete: skipped
            tsv.write_text("\n".join(rows), encoding="utf-8")
            entries, notes = metrics_table.read_rows([str(tsv)], 72.0)
            data = metrics_table.pack(entries, notes)
        self.assertEqual(len(entries), 1)
        self.assertEqual(len(notes), 1)
        self.assertEqual(data[:8], b"CWKM\x01\x20\xe0\x01")
        self.assertEqual(metrics_table.dump(data), ["Arial\t12\tbold\t11\t14\tA=8 a=7"])


if __name__ == "__main__":
    unittest.main()

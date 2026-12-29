import unittest

from ascii_dump import parse_dump, split_note

SAMPLE = """000000 [FileHeader:vers=6,unk=7e1,]0607e100424f424f
0009be [NOP[GroupDef(data0)]]00000000
000836 [Entries(GroupDef):normal,id=1,f1=188,dim?=3x4,]44534554|0000
0009c6 00112233
Skip : 000d1a-000d29
"""


class AsciiDumpTest(unittest.TestCase):
    def test_counts_explained_unexplained_and_skipped_bytes(self):
        dump = parse_dump(SAMPLE)
        self.assertEqual(dump.explained_bytes(), 8 + 4 + 6)
        self.assertEqual(dump.unexplained_bytes(), 4)
        self.assertEqual(dump.skipped, 16)

    def test_names_zones_and_counts_unknown_fields(self):
        lines = parse_dump(SAMPLE).lines
        self.assertEqual([line.zone for line in lines], ["FileHeader", "NOP", "GroupDef", "?"])
        self.assertEqual(lines[2].unknown_fields, 2)  # f1 and dim?
        self.assertEqual(lines[0].unknown_fields, 1)  # unk

    def test_keeps_nested_brackets_inside_the_note(self):
        self.assertEqual(split_note("[NOP[x]]00"), ("NOP[x]", "00"))
        self.assertEqual(split_note("00ff"), ("", "00ff"))


if __name__ == "__main__":
    unittest.main()

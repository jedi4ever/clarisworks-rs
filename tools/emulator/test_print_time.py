"""Tests for print_time.py (run: python3 -m unittest test_print_time)."""

import unittest

from print_time import print_time


class PrintTimeTest(unittest.TestCase):
    def test_reads_laserwriters_creation_date(self) -> None:
        header = b"%!PS-Adobe-3.0\r%%CreationDate: (8:13 PM Tuesday, December 29, 2026)\r"
        self.assertEqual(print_time(header), "2026-12-29T20:13:00")

    def test_morning_and_midnight(self) -> None:
        self.assertEqual(print_time(b"%%CreationDate: (12:05 AM Friday, January 1, 2027)"), "2027-01-01T00:05:00")
        self.assertEqual(print_time(b"%%CreationDate: (9:30 AM Monday, March 2, 2026)"), "2026-03-02T09:30:00")

    def test_no_date(self) -> None:
        self.assertIsNone(print_time(b"%!PS-Adobe-3.0\r%%Creator: x\r"))
        self.assertIsNone(print_time(b"%%CreationDate: (25:99 PM Someday, Smarch 40, 2026)"))


if __name__ == "__main__":
    unittest.main()

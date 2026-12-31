"""Tests for macbinary.py: header fields, CRC, fork padding."""

import struct
import unittest

from macbinary import crc16_xmodem, macbinary


class MacBinaryTest(unittest.TestCase):
    def test_crc_matches_the_xmodem_check_value(self):
        self.assertEqual(crc16_xmodem(b"123456789"), 0x31C3)

    def test_header_holds_name_type_creator_lengths_and_crc(self):
        blob = macbinary("ClarisWorks", b"", b"R" * 130, b"APPLBOBO\x21\x40" + b"\0" * 22)
        self.assertEqual(blob[1], 11)
        self.assertEqual(blob[2:13], b"ClarisWorks")
        self.assertEqual(blob[65:73], b"APPLBOBO")
        self.assertEqual((blob[73], blob[101]), (0x21, 0x40))
        self.assertEqual(struct.unpack(">II", blob[83:91]), (0, 130))
        self.assertEqual((blob[122], blob[123]), (129, 129))
        self.assertEqual(struct.unpack(">H", blob[124:126])[0], crc16_xmodem(blob[:124]))
        self.assertEqual(len(blob), 128 + 256)  # no data fork, the resource fork padded

    def test_names_must_fit_a_mac_file_name(self):
        with self.assertRaises(ValueError):
            macbinary("x" * 64, b"", b"", b"\0" * 32)


if __name__ == "__main__":
    unittest.main()

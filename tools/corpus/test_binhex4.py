"""Tests for binhex4.py and the LibreOffice source of fetch_corpus.py (run from tools/corpus)."""

import hashlib
import tempfile
import unittest
from pathlib import Path

import binhex4
import fetch_corpus


def encode(name: bytes, file_type: bytes, creator: bytes, fork: bytes) -> bytes:
    """A minimal BinHex 4.0 encoder (no run-length coding, zero CRCs) for the tests."""
    header = bytes([len(name)]) + name + b"\0" + file_type + creator + b"\0\0"
    header += len(fork).to_bytes(4, "big") + bytes(4) + b"\0\0"
    raw = (header + fork + b"\0\0").replace(b"\x90", b"\x90\x00")
    bits = "".join(f"{b:08b}" for b in raw)
    bits += "0" * (-len(bits) % 6)
    chars = "".join(binhex4.ALPHABET[int(bits[i : i + 6], 2)] for i in range(0, len(bits), 6))
    lines = "\r".join(chars[i : i + 64] for i in range(0, len(chars), 64))
    return f"(This file must be converted with BinHex 4.0)\r:{lines}:\r".encode("latin-1")


class BinHexTest(unittest.TestCase):
    def test_data_fork_type_and_creator(self) -> None:
        fork = b"\x01\x00H\x00BOBO" + bytes(range(256))
        hqx = encode(b"Sample", b"CWDB", b"BOBO", fork)
        self.assertTrue(binhex4.is_binhex(hqx))
        self.assertEqual(binhex4.data_fork(hqx), ("CWDB", "BOBO", fork))

    def test_run_length_marker(self) -> None:
        self.assertEqual(binhex4.expand_runs(b"a\x90\x04b\x90\x00"), b"aaaab\x90")

    def test_plain_file_is_not_binhex(self) -> None:
        self.assertFalse(binhex4.is_binhex(b"\x01\x00H\x00BOBO"))


class LibreOfficeSourceTest(unittest.TestCase):
    def test_pinned_files_are_checked_and_decoded(self) -> None:
        fork = b"\x04\x00\x00\x00BOBO" + bytes(300)
        published = {"calc/A.hqx": encode(b"A", b"CWDB", b"BOBO", fork), "draw/B.cwk": fork}
        other = encode(b"C", b"RsWs", b"Rslv", b"\x00\x01not ClarisWorks")
        published["calc/C.hqx"] = other
        files = [(path, hashlib.sha256(data).hexdigest()) for path, data in published.items()]
        with tempfile.TemporaryDirectory() as tmp:
            count = fetch_corpus.fetch_libreoffice(Path(tmp), files, published.__getitem__)
            self.assertEqual(count, 2)
            self.assertEqual((Path(tmp) / "calc__A").read_bytes(), fork)
            self.assertEqual((Path(tmp) / "draw__B.cwk").read_bytes(), fork)

    def test_changed_file_is_refused(self) -> None:
        files = [("writer/D.cwk", "0" * 64)]
        with tempfile.TemporaryDirectory() as tmp, self.assertRaises(ValueError):
            fetch_corpus.fetch_libreoffice(Path(tmp), files, lambda _: b"changed")


if __name__ == "__main__":
    unittest.main()

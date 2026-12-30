"""Tests for size_resource (SIZE resource editor for MacBinary files), on a synthetic file."""

import contextlib
import io
import struct
import tempfile
import unittest
import unittest.mock
from pathlib import Path

import size_resource


def resource_fork(size_data: bytes) -> bytes:
    """A minimal resource fork holding one 'SIZE' resource with ID -1."""
    data = struct.pack(">I", len(size_data)) + size_data
    type_list = struct.pack(">H", 0) + struct.pack(">4sHH", b"SIZE", 0, 10)
    ref = struct.pack(">hhI", -1, -1, 0) + b"\0\0\0\0"
    resource_map = bytes(16) + bytes(8) + struct.pack(">HH", 28, 28 + len(type_list) + len(ref)) + type_list + ref
    data_off = 256
    map_off = data_off + len(data)
    header = struct.pack(">IIII", data_off, map_off, len(data), len(resource_map))
    return header + bytes(data_off - 16) + data + resource_map


def macbinary(fork: bytes) -> bytes:
    """MacBinary II wrapper with an empty data fork."""
    head = bytearray(128)
    head[1] = 4
    head[2:6] = b"Test"
    head[65:73] = b"APPLBOBO"
    struct.pack_into(">II", head, 83, 0, len(fork))
    head[122] = head[123] = 129
    struct.pack_into(">H", head, 124, size_resource.crc16_xmodem(bytes(head[:124])))
    return bytes(head) + fork + bytes(size_resource.padded(len(fork)) - len(fork))


class SizeResourceTest(unittest.TestCase):
    def test_crc_reference_value(self) -> None:
        self.assertEqual(size_resource.crc16_xmodem(b"123456789"), 0x31C3)

    def test_sets_preferred_and_minimum(self) -> None:
        original = struct.pack(">HII", 0x58F4, 5000 * 1024, 3500 * 1024)
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "app.bin"
            path.write_bytes(macbinary(resource_fork(original)))
            argv = ["size_resource.py", str(path), "320", "64"]
            with unittest.mock.patch("sys.argv", argv), contextlib.redirect_stdout(io.StringIO()):
                size_resource.main()
            data = path.read_bytes()
        start, length = size_resource.resource_fork_offset(data)
        fork = data[start : start + length]
        [(res_id, offset)] = size_resource.size_resources(fork)
        self.assertEqual(res_id, -1)
        self.assertEqual(struct.unpack(">HII", fork[offset : offset + 10]), (0x58F4, 320 << 20, 64 << 20))
        self.assertEqual(struct.unpack(">H", data[124:126])[0], size_resource.crc16_xmodem(data[:124]))


if __name__ == "__main__":
    unittest.main()

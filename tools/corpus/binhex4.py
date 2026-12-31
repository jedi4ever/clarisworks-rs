"""Data fork of a BinHex 4.0 (.hqx) file (own code after RFC 1741).

LibreOffice's writerperfect test files ship ClarisWorks 1-4 documents as BinHex so the Mac
type/creator survives; the parser reads only the data fork. Same decoder as
tools/other-parsers/hqx_data_fork.py, kept here so `make corpus` needs only this folder.
"""

ALPHABET = "!\"#$%&'()*+,-012345689@ABCDEFGHIJKLMNPQRSTUVXYZ[`abcdefhijklmpqr"
MARKER = 0x90
BANNER = b"(This file must be converted with BinHex"


def is_binhex(data: bytes) -> bool:
    """True when the bytes start (after blank lines) with the BinHex 4.0 banner."""
    return data.lstrip(b"\r\n\t ").startswith(BANNER)


def six_bit_payload(text: str) -> bytes:
    """Decodes the characters between the first and second ':' after the banner."""
    start = text.index(":", text.index("BinHex")) + 1
    end = text.index(":", start)
    values = [ALPHABET.index(c) for c in text[start:end] if c not in "\r\n\t "]
    out = bytearray()
    for i in range(0, len(values) - 3, 4):
        a, b, c, d = values[i : i + 4]
        out += bytes([(a << 2 | b >> 4) & 0xFF, (b << 4 | c >> 2) & 0xFF, (c << 6 | d) & 0xFF])
    tail = values[len(values) - len(values) % 4 :]
    if len(tail) >= 2:
        out.append((tail[0] << 2 | tail[1] >> 4) & 0xFF)
    if len(tail) == 3:
        out.append((tail[1] << 4 | tail[2] >> 2) & 0xFF)
    return bytes(out)


def expand_runs(data: bytes) -> bytes:
    """Undoes the 0x90 run-length coding (0x90 0x00 is a literal 0x90)."""
    out = bytearray()
    i = 0
    while i < len(data):
        byte = data[i]
        if byte == MARKER and i + 1 < len(data):
            count = data[i + 1]
            if count == 0:
                out.append(MARKER)
            elif out:
                out += bytes([out[-1]]) * (count - 1)
            i += 2
            continue
        out.append(byte)
        i += 1
    return bytes(out)


def data_fork(hqx: bytes) -> tuple[str, str, bytes]:
    """Returns the Finder type, creator and data fork of a BinHex 4.0 file."""
    data = expand_runs(six_bit_payload(hqx.decode("latin-1")))
    pos = 1 + data[0] + 1  # name length, name, version byte
    file_type = data[pos : pos + 4].decode("mac_roman")
    creator = data[pos + 4 : pos + 8].decode("mac_roman")
    pos += 8 + 2  # type, creator, flags
    length = int.from_bytes(data[pos : pos + 4], "big")
    pos += 8 + 2  # data and resource lengths, header CRC
    return file_type, creator, data[pos : pos + length]

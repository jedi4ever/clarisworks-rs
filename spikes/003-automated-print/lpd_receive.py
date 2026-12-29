#!/usr/bin/env python3
"""Receive one LPR print job on stdin/stdout and save its data files (PostScript) to a folder.

QEMU's user network starts this per connection (``guestfwd=tcp:10.0.2.100:515-cmd:...``), so
a Mac OS desktop printer of type "Printer (LPR)" pointed at 10.0.2.100 prints into OUT_DIR
without any real network. Protocol: RFC 1179 ("receive a printer job" = 0x02 queue LF, then
0x02 control-file / 0x03 data-file subcommands, each "count name LF", the bytes, one 0x00;
every step is acknowledged with one 0x00 byte).

Usage: lpd_receive.py OUT_DIR    (files: OUT_DIR/job-<ns>-<pid>.ctl and job-<ns>-<pid>-<n>.ps)
"""

import os
import sys
import time
from pathlib import Path

ACK = b"\0"


def read_line(stream) -> bytes:
    """Read up to and including LF (empty at EOF)."""
    line = bytearray()
    while True:
        byte = os.read(stream.fileno(), 1)
        if not byte:
            return bytes(line)
        line += byte
        if byte == b"\n":
            return bytes(line)


def receive_file(stream, count: int, line: bytes, reply) -> bytes:
    """Read ``count`` bytes plus the trailing 0x00 (count 0 = until EOF).

    The Mac OS 9 LPR client (Desktop Printer Spooler) resends the subcommand line after an
    acknowledgement (seen in a packet capture); a repeat of ``line`` at the start of the data
    is acknowledged and dropped. With this version one spooled job went through once (a
    386,638-byte PostScript file; the 40-byte control file arrived as zero bytes); a fresh
    job right before had looped on the repeated line. Not reproduced further: the print
    route moved to LaserWriter 8 "Destination: File" (see README.md).
    """
    data = bytearray()
    while len(data) < len(line) and data == line[: len(data)]:
        byte = os.read(stream.fileno(), 1)
        if not byte:
            return b""
        data += byte
        if data == line:
            data.clear()
            reply(ACK)
            break
    while count == 0 or len(data) < count + 1:
        block = os.read(stream.fileno(), 65536 if count == 0 else count + 1 - len(data))
        if not block:
            break
        data += block
    return bytes(data if count == 0 else data[:count])


def note(out_dir: Path, text: str) -> None:
    """Append one line to OUT_DIR/lpd.log."""
    with (out_dir / "lpd.log").open("a") as handle:
        handle.write(f"{time.ctime()} [{os.getpid()}] {text}\n")


def save_job(out_dir: Path, stream, reply) -> int:
    """Handle the subcommands of one job; returns how many data files were saved."""
    job, saved = f"job-{time.time_ns()}-{os.getpid()}", 0
    while True:
        line = read_line(stream)
        note(out_dir, f"subcommand {line[:40]!r}")
        if not line:
            return saved
        kind, rest = line[:1], line[1:].strip().split(b" ", 1)
        if kind not in (b"\x02", b"\x03") or len(rest) != 2 or not rest[0].isdigit():
            reply(ACK)  # abort (0x01) or unknown: acknowledge and go on
            continue
        reply(ACK)
        data = receive_file(stream, int(rest[0]), line, reply)
        if kind == b"\x03":
            saved += 1
            (out_dir / f"{job}-{saved}.ps").write_bytes(data)
        else:
            (out_dir / f"{job}.ctl").write_bytes(data)
        reply(ACK)


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    out_dir = Path(sys.argv[1])
    out_dir.mkdir(parents=True, exist_ok=True)
    stream, sink = sys.stdin.buffer, sys.stdout.buffer

    def reply(data: bytes) -> None:
        sink.write(data)
        sink.flush()

    command = read_line(stream)
    note(out_dir, f"command {command[:1].hex()} {command[1:].strip()!r}")
    if command[:1] == b"\x02":
        reply(ACK)
        note(out_dir, "acknowledged")
        saved = save_job(out_dir, stream, reply)
        note(out_dir, f"saved {saved} data file(s)")
    elif command[:1] in (b"\x03", b"\x04"):
        reply(b"no entries\n")
    else:
        reply(ACK)


if __name__ == "__main__":
    main()

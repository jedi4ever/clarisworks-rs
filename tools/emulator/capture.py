#!/usr/bin/env python3
"""Capture the guest screen as numbered PNG frames until stopped (for record.sh).

Runs inside the cwk-emu container against the debug QMP socket (the print loop holds the
main one). Each frame is a QMP `screendump` in PNG format; FRAMES/times.txt gets one line
"<frame number> <unix time>" per frame.

Usage: capture.py QMP_DEBUG_SOCKET FRAMES_DIR [INTERVAL_SECONDS]
"""

import sys
import time
from pathlib import Path

from qmp import Qmp


def main() -> None:
    """Entry point: capture until the emulator goes away."""
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    folder = Path(sys.argv[2])
    folder.mkdir(parents=True, exist_ok=True)
    interval = float(sys.argv[3]) if len(sys.argv) > 3 else 0.2
    qmp = Qmp(sys.argv[1])
    with (folder / "times.txt").open("a") as times:
        number = 0
        while True:
            started = time.time()
            try:
                qmp.call("screendump", filename=str(folder / f"{number:05d}.png"), format="png")
            except (OSError, ValueError):
                return
            times.write(f"{number} {started:.2f}\n")
            times.flush()
            number += 1
            time.sleep(max(0.0, interval - (time.time() - started)))


if __name__ == "__main__":
    main()

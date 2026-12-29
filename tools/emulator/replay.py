#!/usr/bin/env python3
"""Replay a recorded GUI session against a running QEMU (inside the cwk-emu container).

A step file has one command per line (blank lines and `#` comments ignored):

  expect NAME X Y W H R G B [TOL] [TIMEOUT]   wait until the mean colour of the box is R,G,B
                                              (each channel within TOL, default 12; TIMEOUT
                                              seconds, default 120); stop with an error if not
  click [X Y [N]]                             (steer the pointer to X,Y and) click N times
  goto X Y                                    steer the pointer only (opens submenus)
  keys COMBO...                               QEMU key chords, e.g. meta_l-p ret
  type TEXT                                   type ASCII text
  sleep SECONDS
  measure NAME X Y W H                        print the box's mean colour (to author steps)

Checkpoints are numbers only, so no screenshot of Apple software is stored in the repo.
On failure the current screen is saved as FAILED-<name>.png next to the QMP socket.

  replay.py SOCK STEPS.txt          run a step file
  replay.py SOCK measure X Y W H    print a box's mean colour now
"""

import shlex
import subprocess
import sys
import time
from pathlib import Path

from pointer import read_ppm
from qmp import Qmp, goto

SHOT = "/tmp/replay.ppm"


def mean_colour(qmp: Qmp, box: list[int]) -> tuple[int, int, int]:
    """Mean RGB of the box X, Y, W, H on the current screen."""
    qmp.call("screendump", filename=SHOT)
    width, _height, pixels = read_ppm(SHOT)
    x, y, w, h = box
    total = [0, 0, 0]
    for row in range(y, y + h):
        start = (row * width + x) * 3
        line = pixels[start : start + 3 * w]
        for channel in range(3):
            total[channel] += sum(line[channel::3])
    count = w * h
    return (total[0] // count, total[1] // count, total[2] // count)


def expect(qmp: Qmp, args: list[str], sock_dir: Path) -> None:
    """Wait for a checkpoint box to reach its colour."""
    name, numbers = args[0], [int(a) for a in args[1:]]
    box, want = numbers[:4], numbers[4:7]
    tolerance = numbers[7] if len(numbers) > 7 else 12
    deadline = time.monotonic() + (numbers[8] if len(numbers) > 8 else 120)
    while True:
        got = mean_colour(qmp, box)
        if all(abs(g - w) <= tolerance for g, w in zip(got, want, strict=True)):
            print(f"ok {name} {got}", flush=True)
            return
        if time.monotonic() > deadline:
            failed = sock_dir / f"FAILED-{name}.png"
            subprocess.run(["convert", SHOT, str(failed)], check=False)
            raise SystemExit(f"checkpoint {name}: box {box} is {got}, expected {want}")
        time.sleep(1)


def run_step(qmp: Qmp, words: list[str], sock_dir: Path) -> None:
    """Execute one step."""
    verb, args = words[0], words[1:]
    if verb == "expect":
        expect(qmp, args, sock_dir)
    elif verb == "click":
        if args:
            goto(qmp, int(args[0]), int(args[1]))
        for _ in range(int(args[2]) if len(args) > 2 else 1):
            qmp.click()
    elif verb == "goto":
        goto(qmp, int(args[0]), int(args[1]))
    elif verb == "keys":
        for combo in args:
            qmp.keys(combo)
    elif verb == "type":
        qmp.type_text(" ".join(args))
    elif verb == "sleep":
        time.sleep(float(args[0]))
    elif verb == "measure":
        print(args[0], *args[1:], *mean_colour(qmp, [int(a) for a in args[1:5]]))
    else:
        raise SystemExit(f"unknown step {verb!r}")


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    sock = sys.argv[1]
    qmp, sock_dir = Qmp(sock), Path(sock).parent
    if sys.argv[2] == "measure":
        print(*mean_colour(qmp, [int(a) for a in sys.argv[3:7]]))
        return
    for number, line in enumerate(Path(sys.argv[2]).read_text().splitlines(), 1):
        words = shlex.split(line, comments=True)
        if words:
            print(f"{sys.argv[2]}:{number}: {' '.join(words)}", flush=True)
            run_step(qmp, words, sock_dir)


if __name__ == "__main__":
    main()

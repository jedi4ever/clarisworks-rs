#!/usr/bin/env python3
"""Mouse gestures for AppleWorks's drawing tools over QMP (used by make_slides.py).

The arrow pointer is found in screendumps (``pointer.py``) only while it is an arrow; over
a document with a drawing tool chosen it is a cross-hair. So a tool gesture first steers
the arrow (pointer tool still chosen) to where the gesture starts, then steers to the tool
in the palette while recording every relative move, clicks the tool, replays the moves
backwards (Mac OS accelerates each step the same way in both directions, so the pointer
lands where it started) and drags.

  slide_gui.py SOCK tool TX TY X1 Y1 X2 Y2   choose the tool at TX,TY, drag X1,Y1 to X2,Y2
  slide_gui.py SOCK drag X1 Y1 X2 Y2         drag with the current tool (arrow)
"""

import sys
import time

import pointer
from qmp import Qmp, goto, shooter

SHOT = "/tmp/slide-gui.ppm"


class Recorder:
    """Wraps a Qmp so every relative move is recorded."""

    def __init__(self, qmp: Qmp) -> None:
        self.qmp, self.moves = qmp, []

    def call(self, command: str, **arguments: object) -> object:
        """Pass through, remembering relative moves."""
        if command == "input-send-event":
            delta = {e["data"]["axis"]: e["data"]["value"] for e in arguments["events"] if e["type"] == "rel"}
            if delta:
                self.moves.append((delta.get("x", 0), delta.get("y", 0)))
        return self.qmp.call(command, **arguments)


def button(qmp: Qmp, down: bool) -> None:
    """Press or release the left button."""
    qmp.call("input-send-event", events=[{"type": "btn", "data": {"down": down, "button": "left"}}])
    time.sleep(0.15)


def replay_back(qmp: Qmp, moves: list[tuple[int, int]]) -> None:
    """Undo recorded moves, last first."""
    for dx, dy in reversed(moves):
        qmp.call("input-send-event", events=[pointer_event("x", -dx), pointer_event("y", -dy)])
        time.sleep(0.02)
    time.sleep(0.3)


def pointer_event(axis: str, value: int) -> dict:
    """One relative axis event."""
    return {"type": "rel", "data": {"axis": axis, "value": value}}


def drag_by(qmp: Qmp, dx: int, dy: int) -> None:
    """Hold the button and move by about (dx, dy) pixels (gain ~0.5 at slow speed)."""
    button(qmp, True)
    pointer.nudge(qmp, dx * 2, dy * 2)
    time.sleep(0.3)
    button(qmp, False)


def tool_drag(qmp: Qmp, tool: tuple[int, int], start: tuple[int, int], end: tuple[int, int]) -> None:
    """Choose the tool at ``tool`` and drag from ``start`` towards ``end``."""
    goto(qmp, *start)
    recorder = Recorder(qmp)
    if not pointer.steer(recorder, shooter(qmp, SHOT), tool):
        raise SystemExit(f"could not reach the tool at {tool}")
    qmp.click()
    time.sleep(0.5)
    replay_back(qmp, recorder.moves)
    drag_by(qmp, end[0] - start[0], end[1] - start[1])


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    qmp, verb, numbers = Qmp(sys.argv[1]), sys.argv[2], [int(v) for v in sys.argv[3:]]
    if verb == "tool" and len(numbers) == 6:
        tool_drag(qmp, (numbers[0], numbers[1]), (numbers[2], numbers[3]), (numbers[4], numbers[5]))
    elif verb == "drag" and len(numbers) == 4:
        goto(qmp, numbers[0], numbers[1])
        drag_by(qmp, numbers[2] - numbers[0], numbers[3] - numbers[1])
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()

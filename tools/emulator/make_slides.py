#!/usr/bin/env python3
"""Host half of guest/make-slides.applescript: build AppleWorks 6 presentations by hand.

The guest signals "slides/<name>/<steps>" after making a new presentation; this loop then
performs the comma-separated steps with keys and mouse gestures (screen positions of
AppleWorks 6.0.4 at 1024x768 with its palettes where they open on the ready image), takes
a screenshot (``<name>.png`` next to the signal log; synthetic content only) and waits
for the next signal. Steps (``_`` in text stands for a space):

  text:X1:Y1:X2:Y2:Words   text tool, drag a frame, type, Enter (ends editing)
  rect:X1:Y1:X2:Y2         rectangle tool (second palette tab), drag
  add                      Controls palette "+": a new slide after the current one
  notes:Words              Notes View, edit the notes box, back to the slide
  paste                    Cmd-V (the guest put a picture on the clipboard)
  transition:N             the slide's transition pop-up, item N (0 None, 1 Box, ...)
  masters / slides         Controls palette tabs
  background               Options > Edit Background (again to leave it)

Usage: make_slides.py QMP_SOCKET SIGNAL_LOG TIMEOUT
"""

import sys
import time
from pathlib import Path

from print_loop import follow, screenshot
from qmp import Qmp, goto
from slide_gui import drag_by, tool_drag

TEXT_TOOL, TOOLS_TAB, DRAW_TAB, RECT_TOOL = (37, 203), (52, 432), (18, 432), (52, 126)
ADD_SLIDE, TRANSITION_POPUP = (891, 182), (930, 324)
MASTERS_TAB, SLIDES_TAB = (905, 414), (935, 414)
OPTIONS_MENU, EDIT_BACKGROUND = (262, 9), (300, 59)
NOTES_BOX = (330, 450)


def click(qmp: Qmp, at: tuple[int, int], times: int = 1) -> None:
    """Steer to ``at`` and click."""
    goto(qmp, *at)
    for _ in range(times):
        qmp.click()
    time.sleep(1.0)


def words(field: str) -> str:
    """Text of a step field."""
    return field.replace("_", " ")


def perform(qmp: Qmp, step: str) -> None:
    """One step."""
    verb, *args = step.split(":")
    numbers = [int(a) for a in args[:4] if a.lstrip("-").isdigit()]
    if verb == "text":
        tool_drag(qmp, TEXT_TOOL, (numbers[0], numbers[1]), (numbers[2], numbers[3]))
        time.sleep(1.0)
        qmp.type_text(words(args[4]))
        qmp.keys("kp_enter")
    elif verb == "rect":
        click(qmp, TOOLS_TAB)
        tool_drag(qmp, RECT_TOOL, (numbers[0], numbers[1]), (numbers[2], numbers[3]))
        click(qmp, DRAW_TAB)
    elif verb == "add":
        click(qmp, ADD_SLIDE)
    elif verb == "notes":
        qmp.keys("shift-meta_l-p")
        time.sleep(2.0)
        click(qmp, NOTES_BOX, 2)
        qmp.keys("meta_l-a")
        qmp.type_text(words(args[0]))
        qmp.keys("kp_enter")
        qmp.keys("shift-meta_l-p")
    elif verb == "paste":
        qmp.keys("meta_l-v")
    elif verb == "transition":
        click(qmp, TRANSITION_POPUP)
        click(qmp, (TRANSITION_POPUP[0] - 30, TRANSITION_POPUP[1] + 16 * int(args[0])))
    elif verb in ("masters", "slides"):
        click(qmp, MASTERS_TAB if verb == "masters" else SLIDES_TAB)
    elif verb == "background":
        click(qmp, OPTIONS_MENU)
        click(qmp, EDIT_BACKGROUND)
    elif verb == "drag":
        goto(qmp, numbers[0], numbers[1])
        drag_by(qmp, numbers[2] - numbers[0], numbers[3] - numbers[1])
    time.sleep(1.5)


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    qmp, log = Qmp(sys.argv[1]), Path(sys.argv[2])
    for event in follow(log, float(sys.argv[3])):
        if event is None:
            continue
        parts = event.strip("/").split("/")
        if parts[0] == "done":
            break
        if parts[0] == "slides" and len(parts) == 3:
            name, steps = parts[1], parts[2]
            for step in steps.split(","):
                if step != "-":
                    try:
                        perform(qmp, step)
                    except SystemExit as error:  # a lost gesture: log it, go on
                        print(f"{name}: {step}: {error}", flush=True)
            screenshot(qmp, log.parent, name)
            print(f"made {name}", flush=True)


if __name__ == "__main__":
    main()

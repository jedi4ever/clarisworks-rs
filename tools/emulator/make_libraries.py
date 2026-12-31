#!/usr/bin/env python3
"""Host half of guest/make-libraries.applescript: build ClarisWorks 5 clip-art libraries by hand.

ClarisWorks 5 has no AppleScript for libraries, so after the guest starts ClarisWorks and
signals "libraries/ready", this driver performs File > Library > New, draws, presses the
palette's Add and Rename buttons and saves the library after each step, varying one thing
per file (positions of ClarisWorks 5.0 at 1024x768 on the ready image, found with
guest/probe-library.applescript):

  lib-rect       one rectangle ("Object 1")
  lib-rect-oval  plus an oval ("Object 2")
  lib-renamed    the oval renamed "Ball"
  lib-text       plus a text box reading "Hello library" ("Object 3")
  lib-group      plus a group of the three ("Object 4")

Then it quits ClarisWorks (Don't Save for the drawing); the guest copies the libraries out.
Screenshots per step go next to the signal log (synthetic content only).

Usage: make_libraries.py QMP_SOCKET SIGNAL_LOG TIMEOUT
"""

import sys
import time
from pathlib import Path

from print_loop import follow, screenshot
from qmp import Qmp, goto
from slide_gui import tool_drag

RECT_TOOL, OVAL_TOOL, TEXT_TOOL = (44, 136), (44, 153), (44, 100)
FILE_MENU, LIBRARY_ITEM, LIBRARY_NEW = (54, 9), (195, 187), (226, 183)
PALETTE_FILE, PALETTE_SAVE_AS = (117, 106), (143, 155)
ADD, DISCLOSURE, RENAME, NAME_FIELD_END = (150, 385), (111, 384), (150, 406), (215, 428)
EMPTY_CANVAS = (450, 300)


def click(qmp: Qmp, at: tuple[int, int]) -> None:
    """Steer to ``at`` and click."""
    goto(qmp, *at)
    qmp.click()
    time.sleep(1.5)


def choose(qmp: Qmp, *path: tuple[int, int]) -> None:
    """Open a menu and choose an item (through submenus) in one QMP session: a sticky menu
    chosen from a later session is ignored."""
    goto(qmp, *path[0])
    qmp.click()
    time.sleep(1.5)
    for at in path[1:]:
        goto(qmp, *at)
        time.sleep(1.0)
    qmp.click()
    time.sleep(2.0)


def save_as(qmp: Qmp, name: str, log: Path) -> None:
    """The palette's File > Save As…, into the dialog's folder (Work:in:, next to ClarisWorks)."""
    choose(qmp, PALETTE_FILE, PALETTE_SAVE_AS)
    qmp.type_text(name)
    qmp.keys("ret")
    time.sleep(3.0)
    screenshot(qmp, log.parent, name)
    print(f"saved {name}", flush=True)


def build(qmp: Qmp, log: Path) -> None:
    """Every library, one change apart."""
    qmp.keys("down")  # New Document: Drawing
    qmp.keys("ret")
    time.sleep(4.0)
    tool_drag(qmp, RECT_TOOL, (150, 150), (300, 250))
    choose(qmp, FILE_MENU, LIBRARY_ITEM, LIBRARY_NEW)
    click(qmp, ADD)
    save_as(qmp, "lib-rect", log)
    tool_drag(qmp, OVAL_TOOL, (320, 420), (460, 520))
    click(qmp, ADD)
    save_as(qmp, "lib-rect-oval", log)
    click(qmp, DISCLOSURE)
    click(qmp, NAME_FIELD_END)
    for _ in range(12):
        qmp.keys("backspace")
    qmp.type_text("Ball")
    click(qmp, RENAME)
    save_as(qmp, "lib-renamed", log)
    tool_drag(qmp, TEXT_TOOL, (330, 600), (560, 640))
    time.sleep(1.0)
    qmp.type_text("Hello library")
    qmp.keys("kp_enter")
    click(qmp, ADD)
    save_as(qmp, "lib-text", log)
    click(qmp, EMPTY_CANVAS)
    qmp.keys("meta_l-a")
    qmp.keys("meta_l-g")
    time.sleep(1.0)
    click(qmp, ADD)
    save_as(qmp, "lib-group", log)
    qmp.keys("meta_l-q")
    time.sleep(3.0)
    qmp.keys("meta_l-d")  # Don't Save the drawing


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    qmp, log = Qmp(sys.argv[1]), Path(sys.argv[2])
    for event in follow(log, float(sys.argv[3])):
        if event is None:
            continue
        if event.strip("/") == "libraries/ready":
            try:
                build(qmp, log)
            except SystemExit as error:  # a lost gesture: log it, the guest still copies out
                print(f"stopped: {error}", flush=True)
                qmp.keys("meta_l-q")
        elif event.strip("/").startswith("done"):
            break


if __name__ == "__main__":
    main()

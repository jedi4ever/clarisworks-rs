#!/usr/bin/env python3
"""Host half of guest/make-library-art.applescript: ClarisWorks 5 libraries whose entries are a
painting and a picture (ADR 0075), made by hand as make_libraries.py makes its shapes.

The guest starts ClarisWorks, puts a small PICT of our own (`make_pict.py`: a black 40 x 20
rectangle) on the clipboard and signals "libraries/ready". This driver opens a drawing,
draws a paint frame with the paint tool and a pencil line in it, adds it to a new library
(saved as lib-paint), pastes the picture, adds it too (lib-paint-picture), then quits
without saving the drawing. Positions: the ready image's ClarisWorks 5.0 at 1024x768 (tool
palette two columns, 17 points a row: paint frame below the text tool; inside a paint frame
the palette adds the paint tools, the pencil at 17,255).

Usage: make_library_art.py QMP_SOCKET SIGNAL_LOG TIMEOUT
"""

import sys
import time
from pathlib import Path

from make_libraries import ADD, FILE_MENU, LIBRARY_ITEM, LIBRARY_NEW, choose, click, save_as
from print_loop import follow, screenshot
from qmp import Qmp
from slide_gui import tool_drag

PAINT_TOOL, ARROW_TOOL, PENCIL_TOOL = (44, 117), (22, 100), (17, 255)


def build(qmp: Qmp, log: Path) -> None:
    """The two libraries."""
    qmp.keys("down")  # New Document: Drawing
    qmp.keys("ret")
    time.sleep(4.0)
    tool_drag(qmp, PAINT_TOOL, (150, 150), (300, 250))
    time.sleep(1.5)
    screenshot(qmp, log.parent, "paint-frame")
    tool_drag(qmp, PENCIL_TOOL, (170, 170), (260, 215))  # a diagonal pencil line
    screenshot(qmp, log.parent, "paint-stroke")
    click(qmp, ARROW_TOOL)
    click(qmp, (160, 160))
    choose(qmp, FILE_MENU, LIBRARY_ITEM, LIBRARY_NEW)
    click(qmp, ADD)
    save_as(qmp, "lib-paint", log)
    click(qmp, (450, 500))
    qmp.keys("meta_l-v")
    time.sleep(2.0)
    screenshot(qmp, log.parent, "pasted")
    click(qmp, ADD)
    save_as(qmp, "lib-paint-picture", log)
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

#!/usr/bin/env python3
"""Host half of guest/make-tables.applescript: fill AppleWorks 6's Insert Table dialog.

The guest signals "table/<name>/<rows>/<columns>/<cells>" right before it opens Table >
Insert Table... (the dialog blocks the guest script). This loop waits for the dialog, types
the row count (the Rows field has the focus), Tab, the column count, Return; then types the
cell texts (comma-separated in the signal, "-" for none, "_" for a space) with Tab between
cells, and takes a screenshot (``<name>.png`` next to the signal log; synthetic content only).
Stops at "done/all" or after TIMEOUT seconds.

Usage: make_tables.py QMP_SOCKET SIGNAL_LOG TIMEOUT
"""

import sys
import time
from pathlib import Path

from print_loop import follow, screenshot
from qmp import Qmp

DIALOG_WAIT = 6  # seconds for the Insert Table dialog to come up
TABLE_WAIT = 4  # seconds for the table to be drawn after Return


def cells_of(field: str) -> list[str]:
    """Cell texts from the signal's last field."""
    if field == "-":
        return []
    return [cell.replace("_", " ") for cell in field.split(",")]


def fill(qmp: Qmp, rows: str, columns: str, cells: list[str]) -> None:
    """Answer the dialog, then type the cells."""
    time.sleep(DIALOG_WAIT)
    qmp.type_text(rows)
    qmp.keys("tab")
    qmp.type_text(columns)
    qmp.keys("ret")
    time.sleep(TABLE_WAIT)
    for index, text in enumerate(cells):
        if index:
            qmp.keys("tab")
        qmp.type_text(text)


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
        if parts[0] == "table" and len(parts) == 5:
            name, rows, columns, cells = parts[1:]
            fill(qmp, rows, columns, cells_of(cells))
            time.sleep(2)
            screenshot(qmp, log.parent, name)
            print(f"filled {name}", flush=True)


if __name__ == "__main__":
    main()

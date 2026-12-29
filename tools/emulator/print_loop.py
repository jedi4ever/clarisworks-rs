#!/usr/bin/env python3
"""Host half of the print job: answer the guest's signals by driving AppleWorks's print dialog.

The guest job (guest/print-documents.applescript) opens one document at a time and signals
"opening/<doc>", then "ready/<doc>", then "printed/<doc>" or "failed/<doc>" (see
signal_receive.py). On "ready" this loop presses Cmd-P, sets the LaserWriter 8 Destination
popup to "File", clicks Save and accepts the proposed file name ("<window>.ps" in the
AppleWorks 6 folder). Stuck states get a screenshot (STUCK-<doc>-<n>.png next to the signal
log; it shows document content: keep it on the emulator host) and a key press:
- an AppleWorks alert (e.g. "created by a previous version", "margins smaller than the
  minimum"), recognised by its OK button: Return, which accepts it;
- anything else that stalls "opening" (ALERT_WAIT) or "ready" (PRINT_WAIT): Escape (never
  Return: it would type into the document).
Stops at "done/all" or after TIMEOUT seconds. Coordinates are those of the 1024x768 screen.

Usage: print_loop.py QMP_SOCKET SIGNAL_LOG TIMEOUT
"""

import subprocess
import sys
import time
from pathlib import Path

from qmp import Qmp, goto
from replay import mean_colour

ALERT_WAIT = 30  # seconds after "opening" without "ready"
PRINT_WAIT = 240  # seconds after "ready" without the next signal
DESTINATION_POPUP = (705, 55)
DESTINATION_FILE = (693, 72)
SAVE_BUTTON = (712, 309)
# Checkpoints (mean grey of a screen box, measured on LaserWriter 8.7.1's dialog):
PRINT_DIALOG = (265, 30, 495, 305)  # 208 while the print dialog is up
DESTINATION_TEXT = (666, 48, 60, 14)  # 199 for "File", 178 for "Printer"
DESTINATION_IS_FILE = 199
DESTINATION_IS_PRINTER = 178
ALERT_OK = (630, 232, 80, 26)  # 167: the OK button of a standard alert
ALERT_EDGE = (306, 146, 6, 120)  # 221: the alert's left edge


def looks(qmp: Qmp, box: tuple[int, int, int, int], grey: int, tolerance: int = 3) -> bool:
    """True when the box's mean colour is the given grey (all channels within tolerance)."""
    return all(abs(channel - grey) <= tolerance for channel in mean_colour(qmp, list(box)))


def wait_for(qmp: Qmp, box: tuple[int, int, int, int], grey: int, seconds: float) -> bool:
    """Poll until ``looks`` is true or the time is up."""
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if looks(qmp, box, grey):
            return True
        time.sleep(1)
    return False


def alert_up(qmp: Qmp) -> bool:
    """A standard AppleWorks alert (e.g. "previous version", "margins") with its OK button."""
    return looks(qmp, ALERT_OK, 167, 4) and looks(qmp, ALERT_EDGE, 221)


def wait_for_dialog(qmp: Qmp, seconds: float) -> bool:
    """Wait for the print dialog, accepting alerts that come first (never typing blindly)."""
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        if looks(qmp, DESTINATION_TEXT, DESTINATION_IS_PRINTER) and looks(qmp, PRINT_DIALOG, 208):
            return True
        if alert_up(qmp):
            qmp.keys("ret")
        time.sleep(1)
    return False


def print_to_file(qmp: Qmp) -> str:
    """Cmd-P, Destination: File (checked), Save, accept the file name; returns a status."""
    for _attempt in range(3):
        time.sleep(1)
        qmp.keys("meta_l-p")
        if wait_for_dialog(qmp, 20):
            break
    else:
        return "no print dialog"
    for _attempt in range(3):
        goto(qmp, *DESTINATION_POPUP)
        qmp.click()
        goto(qmp, *DESTINATION_FILE)
        qmp.click()
        if wait_for(qmp, DESTINATION_TEXT, DESTINATION_IS_FILE, 3):
            break
    else:
        return "destination not set to File"
    goto(qmp, *SAVE_BUTTON)
    qmp.click()
    time.sleep(4)
    qmp.keys("ret")
    return "sent"


def screenshot(qmp: Qmp, folder: Path, label: str) -> None:
    """Save the screen as PNG for the log."""
    ppm = folder / f"{label}.ppm"
    qmp.call("screendump", filename=str(ppm))
    subprocess.run(["convert", str(ppm), str(folder / f"{label}.png")], check=False)
    ppm.unlink(missing_ok=True)


def follow(log: Path, timeout: float):
    """Yield new signal paths from the log as they arrive (None every second when idle)."""
    seen, deadline = 0, time.monotonic() + timeout
    while time.monotonic() < deadline:
        lines = log.read_text().splitlines() if log.exists() else []
        for line in lines[seen:]:
            yield line.split(" ", 1)[1]
        seen = len(lines)
        yield None
        time.sleep(1)


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 4:
        raise SystemExit(__doc__)
    qmp, log = Qmp(sys.argv[1]), Path(sys.argv[2])
    state, since, doc, tries = "idle", time.monotonic(), "", 0
    for event in follow(log, float(sys.argv[3])):
        now = time.monotonic()
        if event is None:
            if state == "opening" and alert_up(qmp):
                print(f"alert while opening {doc}: Return", flush=True)
                qmp.keys("ret")
                time.sleep(2)
                continue
            limit = {"opening": ALERT_WAIT, "ready": PRINT_WAIT}.get(state)
            if limit is not None and now - since > limit:
                tries += 1
                screenshot(qmp, log.parent, f"STUCK-{doc}-{tries}")
                key = "ret" if alert_up(qmp) else "esc"
                print(f"stuck {state} {doc}: pressing {key}", flush=True)
                qmp.keys(key)
                since = now
            continue
        print(f"{time.time():.1f} {event}", flush=True)
        parts = event.strip("/").split("/")
        state, since, doc = parts[0], now, parts[-1]
        if state == "opening":
            tries = 0
        elif state == "ready":
            print(f"print dialog: {print_to_file(qmp)}", flush=True)
        elif state == "done":
            return
    raise SystemExit("print loop timed out")


if __name__ == "__main__":
    main()

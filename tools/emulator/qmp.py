#!/usr/bin/env python3
"""Drive a running QEMU through its QMP socket: screenshots, keys, mouse, quit.

Runs inside the cwk-emu container (it needs the socket path, not network).

  qmp.py SOCK shot OUT.png          screendump, converted to PNG
  qmp.py SOCK keys "cmd-p" "ret"    QEMU key names joined with "-" (sendkey syntax)
  qmp.py SOCK type "some text"      type ASCII text
  qmp.py SOCK goto X Y              steer the arrow pointer to pixel X,Y (closed loop)
  qmp.py SOCK click [X Y [N]]       (go to X,Y and) click N times (2 = double-click)
  qmp.py SOCK quit                  stop the emulator
"""

import json
import socket
import subprocess
import sys
import time

from pointer import steer

SHIFTED = {
    "!": "1", "@": "2", "#": "3", "$": "4", "%": "5", "^": "6", "&": "7", "*": "8",
    "(": "9", ")": "0", "_": "minus", "+": "equal", "{": "bracket_left",
    "}": "bracket_right", "|": "backslash", ":": "semicolon", '"': "apostrophe",
    "<": "comma", ">": "dot", "?": "slash", "~": "grave_accent",
}  # fmt: skip
PLAIN = {
    " ": "spc", "-": "minus", "=": "equal", "[": "bracket_left", "]": "bracket_right",
    "\\": "backslash", ";": "semicolon", "'": "apostrophe", ",": "comma", ".": "dot",
    "/": "slash", "`": "grave_accent", "\n": "ret", "\t": "tab",
}  # fmt: skip


class Qmp:
    """A minimal QMP client (one command at a time)."""

    def __init__(self, path: str) -> None:
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.connect(path)
        self.file = self.sock.makefile("rw")
        self.file.readline()
        self.call("qmp_capabilities")

    def call(self, command: str, **arguments: object) -> object:
        """Send one command and return its result (events are skipped)."""
        self.file.write(json.dumps({"execute": command, "arguments": arguments}) + "\n")
        self.file.flush()
        while True:
            reply = json.loads(self.file.readline())
            if "return" in reply:
                return reply["return"]
            if "error" in reply:
                raise SystemExit(f"{command}: {reply['error']}")

    def keys(self, combo: str, hold_ms: int = 80) -> None:
        """Press a chord such as 'meta_l-p' (QEMU qcode names joined with '-')."""
        names = [{"type": "qcode", "data": k} for k in combo.split("-")]
        self.call("send-key", keys=names, **{"hold-time": hold_ms})
        time.sleep(0.12)

    def type_text(self, text: str) -> None:
        """Type ASCII text key by key."""
        for char in text:
            if char.isalpha() and char.isupper():
                self.keys("shift-" + char.lower())
            elif char in SHIFTED:
                self.keys("shift-" + SHIFTED[char])
            elif char in PLAIN:
                self.keys(PLAIN[char])
            else:
                self.keys(char)

    def pointer(self, events: list[dict]) -> None:
        """Send raw input events."""
        self.call("input-send-event", events=events)
        time.sleep(0.05)

    def click(self, button: str = "left") -> None:
        """Press and release a mouse button."""
        for down in (True, False):
            self.pointer([{"type": "btn", "data": {"down": down, "button": button}}])
            time.sleep(0.08)


def axis(name: str, value: int) -> dict:
    """A relative pointer event."""
    return {"type": "rel", "data": {"axis": name, "value": value}}


def shooter(qmp: Qmp, path: str):
    """A function that takes a screendump to ``path`` and returns the path."""

    def shot() -> str:
        qmp.call("screendump", filename=path)
        return path

    return shot


def goto(qmp: Qmp, x: int, y: int, attempts: int = 4) -> None:
    """Steer the pointer or fail loudly.

    Retries after a pause: while the guest is busy the pointer is a watch (not found), and on
    a loaded host the guest lags behind the moves (the gain estimate overshoots).
    """
    for attempt in range(attempts):
        if steer(qmp, shooter(qmp, "/tmp/qmp-pointer.ppm"), (x, y)):
            return
        time.sleep(2 + 2 * attempt)
    raise SystemExit(f"could not move the pointer to {x},{y}")


def main() -> None:
    """Entry point."""
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    qmp, verb, args = Qmp(sys.argv[1]), sys.argv[2], sys.argv[3:]
    if verb == "shot":
        ppm = args[0] + ".ppm"
        qmp.call("screendump", filename=ppm)
        subprocess.run(["convert", ppm, args[0]], check=True)
        subprocess.run(["rm", "-f", ppm], check=True)
    elif verb == "keys":
        for combo in args:
            qmp.keys(combo)
    elif verb == "type":
        qmp.type_text(" ".join(args))
    elif verb == "goto":
        goto(qmp, int(args[0]), int(args[1]))
    elif verb == "click":
        if args:
            goto(qmp, int(args[0]), int(args[1]))
        for _ in range(int(args[2]) if len(args) > 2 else 1):
            qmp.click()
    elif verb == "quit":
        qmp.call("quit")
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()

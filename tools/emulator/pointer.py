"""Find the Mac OS arrow pointer in a screendump and steer the (accelerated) USB mouse to a point.

Mac OS 9 ignores QEMU's absolute usb-tablet and accelerates relative mouse motion, so a
requested move of N units lands somewhere between 0.2N and 0.6N pixels depending on speed.
We close the loop instead: screendump, locate the arrow, move, repeat.
The arrow is black with a white outline; its tip row is white-black-white and each of the
next rows holds one more black pixel (1, 2, 3 ... 7), which is distinctive enough to match.
"""

import time

BLACK, WHITE = b"\0\0\0", b"\xff\xff\xff"


def read_ppm(path: str) -> tuple[int, int, bytes]:
    """Return (width, height, RGB bytes) of a binary PPM written by QEMU's screendump."""
    with open(path, "rb") as handle:
        data = handle.read()
    fields, offset = [], 0
    while len(fields) < 4:
        while data[offset : offset + 1].isspace():
            offset += 1
        end = offset
        while not data[end : end + 1].isspace():
            end += 1
        fields.append(data[offset:end])
        offset = end
    return int(fields[1]), int(fields[2]), data[offset + 1 :]


def is_arrow(pixels: bytes, width: int, x: int, y: int) -> bool:
    """True when rows y..y+6 below the tip at (x, y) have 1..7 black pixels between white."""
    for row in range(7):
        start = ((y + row) * width + x) * 3
        run = pixels[start : start + 3 * (row + 2)]
        if run[: 3 * (row + 1)] != BLACK * (row + 1) or run[3 * (row + 1) :] != WHITE:
            return False
        left = start - 3
        if pixels[left : left + 3] != WHITE:
            return False
    return True


def find_pointer(path: str) -> tuple[int, int] | None:
    """Pixel position of the arrow tip, or None (pointer hidden or not an arrow)."""
    width, height, pixels = read_ppm(path)
    needle = WHITE + BLACK + WHITE
    position = pixels.find(needle)
    while position >= 0:
        if position % 3 == 0:
            pixel = position // 3 + 1
            x, y = pixel % width, pixel // width
            if y + 7 < height and x + 9 < width and is_arrow(pixels, width, x, y):
                return x, y
        position = pixels.find(needle, position + 3)
    return None


def nudge(qmp, dx: int, dy: int) -> None:
    """One relative move in small steps (the guest accelerates large single events)."""
    steps = max(1, (max(abs(dx), abs(dy)) + 3) // 4)
    for step in range(steps):
        ex = dx * (step + 1) // steps - dx * step // steps
        ey = dy * (step + 1) // steps - dy * step // steps
        events = [
            {"type": "rel", "data": {"axis": "x", "value": ex}},
            {"type": "rel", "data": {"axis": "y", "value": ey}},
        ]
        qmp.call("input-send-event", events=events)
        time.sleep(0.02)
    time.sleep(0.2)


def locate(qmp, shot) -> tuple[int, int] | None:
    """Find the pointer, nudging it away from an edge or (last) home to the menu bar.

    Over text the pointer is an I-beam, which we do not match; the top-left corner is in
    the menu bar, where it is always the arrow.
    """
    for dx, dy in ((0, 0), (-60, -60), (60, 60), (-4000, -4000), (40, 4)):
        if dx:
            nudge(qmp, dx, dy)
        here = find_pointer(shot())
        if here is not None:
            return here
    return None


def steer(qmp, shot, target: tuple[int, int], tries: int = 15) -> bool:
    """Move the pointer to ``target``; ``shot()`` returns a fresh screendump path.

    The pixels-per-unit gain is re-estimated after every move (acceleration varies).
    """
    gain, here = 0.25, locate(qmp, shot)
    for _ in range(tries):
        if here is None:
            return False
        dx, dy = target[0] - here[0], target[1] - here[1]
        if abs(dx) <= 1 and abs(dy) <= 1:
            return True
        units = (round(0.8 * dx / gain), round(0.8 * dy / gain))
        units = tuple(u if u else (1 if d > 0 else -1 if d < 0 else 0) for u, d in zip(units, (dx, dy), strict=True))
        nudge(qmp, *units)
        before, here = here, locate(qmp, shot)
        if here is not None:
            moved = abs(here[0] - before[0]) + abs(here[1] - before[1])
            asked = abs(units[0]) + abs(units[1])
            if moved and asked:
                gain = min(2.0, max(0.05, moved / asked))
    return False

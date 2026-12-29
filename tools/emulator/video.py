#!/usr/bin/env python3
"""Plan the demo video (record.sh): which frames, how long each, plus the closing comparison.

Inputs in RUN_DIR: frames/NNNNN.png + frames/times.txt (capture.py), signals.log (the guest's
opening/ready/printed signals), aw.png (AppleWorks's printed page 1) and ours.png (our
`cwk pdf` page 1). Boot and idle stretches play SPEEDUP times faster; from "opening" to
3 s after "printed" plays at real speed, except frames identical to the one before
(waiting). Writes RUN_DIR/video.ffconcat (ffmpeg concat demuxer, durations per frame),
RUN_DIR/compare.png (both pages side by side, labelled) and RUN_DIR/poster.txt (the
frame to use as poster: the print dialog).

Usage: video.py RUN_DIR [SPEEDUP]
"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

SIZE = (1024, 768)
COMPARE_SECONDS = 4.0


def signal_times(log: Path) -> dict[str, float]:
    """First time of each event kind (opening, ready, printed, ...)."""
    events: dict[str, float] = {}
    for line in log.read_text().splitlines():
        stamp, _, path = line.partition(" ")
        events.setdefault(path.strip("/").split("/")[0], float(stamp))
    return events


def compare_frame(run: Path) -> Path:
    """Both first pages side by side on a 1024x768 canvas, labelled."""
    canvas = Image.new("RGB", SIZE, (90, 90, 110))
    draw = ImageDraw.Draw(canvas)
    try:
        font = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", 26)
    except OSError:
        font = ImageFont.load_default(size=26)
    for index, (name, label) in enumerate((("aw.png", "AppleWorks 6"), ("ours.png", "clarisworks-rs"))):
        page = Image.open(run / name).convert("RGB")
        page.thumbnail((480, 660))
        left = 24 + index * 512 + (480 - page.width) // 2
        canvas.paste(page, (left, 84))
        width = draw.textlength(label, font=font)
        draw.text((24 + index * 512 + (480 - width) / 2, 30), label, font=font, fill="white")
    path = run / "compare.png"
    canvas.save(path)
    return path


def main() -> None:
    """Entry point."""
    run = Path(sys.argv[1])
    speedup = float(sys.argv[2]) if len(sys.argv) > 2 else 10.0
    events = signal_times(run / "signals.log")
    real_from, real_to = events["opening"], events.get("printed", events["opening"] + 60) + 3
    frames = [line.split() for line in (run / "frames/times.txt").read_text().splitlines()]
    lines, poster, previous = ["ffconcat version 1.0"], None, b""
    for (number, stamp), following in zip(frames, frames[1:], strict=False):
        start, end = float(stamp), float(following[1])
        if start > real_to:
            break
        pixels = Image.open(run / f"frames/{int(number):05d}.png").tobytes()
        idle, previous = pixels == previous, pixels
        real = real_from <= start and not idle  # an unchanged screen is idle: sped up too
        duration = end - start if real else (end - start) / speedup
        lines += [f"file frames/{int(number):05d}.png", f"duration {duration:.3f}"]
        if poster is None and start >= events.get("ready", real_from) + 8:
            poster = f"frames/{int(number):05d}.png"
    compare = compare_frame(run)
    lines += [f"file {compare.name}", f"duration {COMPARE_SECONDS}", f"file {compare.name}"]
    (run / "video.ffconcat").write_text("\n".join(lines) + "\n")
    (run / "poster.txt").write_text((poster or compare.name) + "\n")


if __name__ == "__main__":
    main()

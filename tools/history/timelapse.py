"""Render docs/media/timelapse.{mp4,gif,png}: the capability checklist going green over time.

Usage: uv run --with matplotlib tools/history/timelapse.py [OUT_DIR]   (default docs/media)

One frame per 2 minutes of project time from 29 Dec 09:30 to just after the last step in
docs/history (20 frames a
second, so a minute of video is 40 project hours), the night with no merges (02:10-07:20)
skipped behind a card, and a title card at the end. Frames go to a temporary directory under
$TMPDIR, deleted afterwards; the system ffmpeg encodes the MP4 (H.264) and the GIF.
Data: docs/history/capabilities.toml, captions.toml and measurements.toml, and the git
history of docs/learnings/libmwaw-parity.md (parity_history.py). Public data and the
aggregate counts of docs/HISTORY.md only.
"""

import os
import shutil
import subprocess
import sys
import tempfile
from datetime import timedelta
from pathlib import Path

import matplotlib as mpl

mpl.use("agg")
import matplotlib.pyplot as plt  # noqa: E402
import parity_history  # noqa: E402
from capabilities import CAPTIONS, COLUMNS, DONE  # noqa: E402
from data import t  # noqa: E402
from timelapse_draw import frame, state_at  # noqa: E402

FPS, STEP = 20, timedelta(minutes=2)
FIRST = t("12-29 09:36")  # the first commit
# The last step or caption in docs/history decides where the video ends.
LAST = max(t(at) for _, items in COLUMNS for _, steps in items for at, _ in steps)
LAST = max(LAST, *(t(at) for at, _ in CAPTIONS))
START, END = t("12-29 09:30"), LAST + timedelta(minutes=6)
NIGHT = (t("12-30 02:10"), t("12-30 07:20"))
# The fourth day's pause (after release 1.2.0's night) is skipped the same way, with its own card.
PAUSE = (t("12-31 23:20"), t("2027-01-01 12:00"))
NIGHT_S, HOLD_S, TITLE_S = 2.0, 1.0, 5.0
FFMPEG = shutil.which("ffmpeg") or "/usr/bin/ffmpeg"


def moments():
    """(time, overlay, copies) for every rendered frame, in order."""
    now = START
    while now <= NIGHT[0]:
        yield now, None, 1
        now += STEP
    night = ("card", "Night: 02:10 → 07:20", "five hours without a merge, fast-forwarded")
    yield NIGHT[0], night, int(NIGHT_S * FPS)
    now = NIGHT[1]
    while now <= END:
        if PAUSE[0] <= now < PAUSE[1]:
            yield PAUSE[0], ("card", "New Year: 23:20 → 12:00", "no merges, fast-forwarded"), int(NIGHT_S * FPS)
            now = PAUSE[1]
        yield now, None, 1
        now += STEP
    yield END, None, int(HOLD_S * FPS)
    tiles = [state_at(steps, END)[0] for _, items in COLUMNS for _, steps in items]
    hours = round((LAST - FIRST).total_seconds() / 3600)
    span = f"{FIRST:%d %b %H:%M} → {LAST:%d %b %H:%M} UTC"
    sub = f"{span} · {tiles.count(DONE)} of {len(tiles)} capabilities green"
    yield END, ("banner", f"clarisworks-rs: {hours} hours", sub), int(TITLE_S * FPS)


def render(frames: Path) -> int:
    table = parity_history.history()
    fig = plt.figure(figsize=(12.8, 7.2), dpi=100, facecolor="#ffffff")
    n = 0
    for now, overlay, copies in moments():
        frame(fig, now, parity_history.at(table, now), (START, END, NIGHT), overlay)
        first = frames / f"{n:05d}.png"
        fig.savefig(first, facecolor="#ffffff")
        for k in range(1, copies):
            os.link(first, frames / f"{n + k:05d}.png")
        n += copies
    plt.close(fig)
    return n


def ffmpeg(*args: str) -> None:
    subprocess.run([FFMPEG, "-hide_banner", "-loglevel", "error", "-y", *args], check=True)


def encode(frames: Path, out: Path, count: int) -> None:
    src = ["-framerate", str(FPS), "-i", str(frames / "%05d.png")]
    ffmpeg(
        *src,
        *("-c:v", "libx264", "-preset", "slow", "-crf", "26", "-pix_fmt", "yuv420p"),
        *("-movflags", "+faststart", str(out / "timelapse.mp4")),
    )
    gif = (
        "fps=10,scale=800:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96[p];"
        "[b][p]paletteuse=dither=none:diff_mode=rectangle"
    )
    ffmpeg(*src, "-vf", gif, str(out / "timelapse.gif"))
    # The poster: the final state, without the title card.
    shutil.copy(frames / f"{count - int(TITLE_S * FPS) - 1:05d}.png", out / "timelapse.png")


def main(out: Path) -> None:
    with tempfile.TemporaryDirectory(prefix="timelapse-") as tmp:
        count = render(Path(tmp))
        encode(Path(tmp), out, count)
    for name in ("timelapse.mp4", "timelapse.gif", "timelapse.png"):
        size = (out / name).stat().st_size
        print(f"{out / name}: {size / 1e6:.2f} MB")
    print(f"{count} frames, {count / FPS:.1f} s")


if __name__ == "__main__":
    main(Path(sys.argv[1] if len(sys.argv) > 1 else "docs/media"))

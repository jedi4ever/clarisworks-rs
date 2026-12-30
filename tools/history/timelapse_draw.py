"""Draw one timelapse frame (1280 x 720 px) for tools/history/timelapse.py.

Coordinates are pixels from the top left. Colours are colour-blind safe (Okabe-Ito bluish
green and orange, vermillion for missing), and every state also has its own glyph.
"""

from datetime import datetime, timedelta

import matplotlib as mpl
from capabilities import CAPTIONS, COLUMNS, DONE, PARTIAL
from data import DAY_ONE, PRINT, PUBLIC_PAGES, t
from matplotlib.patches import Rectangle

mpl.rcParams["font.family"] = ["Liberation Sans", "DejaVu Sans"]
NARROW = ["Liberation Sans Narrow", "DejaVu Sans"]
INK, MUTED, BG = "#212529", "#6c757d", "#ffffff"
FILL = {None: "#e9ecef", PARTIAL: "#e69f00", DONE: "#009e73"}
TEXT = {None: "#5c636a", PARTIAL: "#2b1d00", DONE: "#ffffff"}
GLYPH = {None: "○", PARTIAL: "◐", DONE: "✓"}
SQUARE = {"done": "#009e73", "partial": "#e69f00", "missing": "#d55e00", "na": "#ced4da", None: "#f1f3f5"}
FLASH = timedelta(minutes=16)
COL_X, COL_W, COL_GAP, TILE_Y, TILE_H, TILE_PITCH = 24, 182, 6, 146, 36, 41
PANEL_X, PANEL_W = 972, 284
GAUGES = [
    ("Text like libmwaw's", "346 public files", DAY_ONE[0][2]),
    ("Page 1 like the saved preview", "1,364 private files", DAY_ONE[1][2]),
    ("Words in place in AppleWorks's print", "800 private files", PRINT[0][2]),
    ("Same page count as AppleWorks", "340 public files", PUBLIC_PAGES),
]


def state_at(steps: list[tuple[str, str]], now: datetime) -> tuple[str | None, datetime | None]:
    seen = [(state, t(stamp)) for stamp, state in steps if t(stamp) <= now]
    return seen[-1] if seen else (None, None)


def text(ax, x, y, s, size, **kw):
    kw.setdefault("color", INK)
    kw.setdefault("va", "center")
    return ax.text(x, y, s, fontsize=size, **kw)


def fit(ax, label, xy, width, size, **kw):
    """A label shrunk (down to 14.5 pt) until it fits `width` px."""
    renderer = ax.figure.canvas.get_renderer()
    item = text(ax, *xy, label, size, **kw)
    while size > 14.5 and item.get_window_extent(renderer).width > width:
        size -= 0.5
        item.set_fontsize(size)
    return item


def tile(ax, xy, label, step, now):
    (x, y), (state, since) = xy, step
    ax.add_patch(Rectangle((x, y), COL_W, TILE_H, facecolor=FILL[state], edgecolor="none"))
    if since is not None and now - since < FLASH:
        fade = 1 - (now - since) / FLASH
        glow = "#56b4e9" if state == DONE else "#f0e442"
        ax.add_patch(
            Rectangle((x - 2, y - 2), COL_W + 4, TILE_H + 4, fill=False, edgecolor=glow, linewidth=1 + 5 * fade)
        )
        ax.add_patch(Rectangle((x, y), COL_W, TILE_H, facecolor="#ffffff", alpha=0.45 * fade, edgecolor="none"))
    text(ax, x + 7, y + TILE_H / 2, GLYPH[state], 15, color=TEXT[state], fontfamily="DejaVu Sans", fontweight="bold")
    fit(ax, label, (x + 28, y + TILE_H / 2 + 1), COL_W - 32, 15.5, color=TEXT[state], fontfamily=NARROW)


def legend(ax):
    x = COL_X
    for state, name in ((None, "not started"), (PARTIAL, "partial"), (DONE, "done")):
        ax.add_patch(Rectangle((x, 690), 26, 24, facecolor=FILL[state], edgecolor="none"))
        text(ax, x + 5, 702, GLYPH[state], 14, color=TEXT[state], fontfamily="DejaVu Sans", fontweight="bold")
        item = text(ax, x + 32, 703, name, 15, color=MUTED)
        x += 32 + item.get_window_extent(ax.figure.canvas.get_renderer()).width + 22


def checklist(ax, now):
    for i, (title, items) in enumerate(COLUMNS):
        x = COL_X + i * (COL_W + COL_GAP)
        states = [state_at(steps, now) for _, steps in items]
        text(ax, x, 126, title, 16, fontweight="bold")
        for j, ((label, _), step) in enumerate(zip(items, states, strict=True)):
            tile(ax, (x, TILE_Y + j * TILE_PITCH), label, step, now)


def parity(ax, table):
    x0, y0, pitch, size = PANEL_X, 148, 21.9, 19
    text(ax, x0, 126, "libmwaw parity table", 16, fontweight="bold")
    rows = table or [None] * 65
    for k, state in enumerate(rows):
        r, c = divmod(k, 13)
        ax.add_patch(Rectangle((x0 + c * pitch, y0 + r * pitch), size, size, facecolor=SQUARE[state], edgecolor="none"))
    y = y0 + 5 * pitch + 16
    if table is None:
        text(ax, x0, y, "not written yet (13:28)", 15, color=MUTED)
        return
    counts = [(k, sum(s == k for s in rows)) for k in ("done", "partial", "missing", "na")]
    names = {"done": "done", "partial": "partial", "missing": "missing", "na": "n/a"}
    for n, (k, count) in enumerate(counts):
        cx, cy = x0 + (n % 2) * 150, y + (n // 2) * 25
        ax.add_patch(Rectangle((cx, cy - 7), 14, 14, facecolor=SQUARE[k], edgecolor="none"))
        text(ax, cx + 20, cy, f"{count} {names[k]}", 15)


def eased(points, now, ramp=timedelta(minutes=14)):
    """The series' value at `now`, sliding from the previous value over `ramp`."""
    seen = [(t(s), v) for s, v in points if t(s) <= now]
    if not seen:
        return None
    if len(seen) == 1:
        return seen[0][1]
    (_, before), (when, after) = seen[-2], seen[-1]
    k = min(1.0, (now - when) / ramp)
    return before + (after - before) * k


def gauges(ax, now):
    x0, y = PANEL_X, 380
    text(ax, x0, y - 30, "The rulers (percent)", 16, fontweight="bold")
    for label, sub, points in GAUGES:
        value = eased(points, now)
        colour = INK if value is not None else "#adb5bd"
        fit(ax, label, (x0, y), PANEL_W, 15.5, color=colour, fontfamily=NARROW)
        track = PANEL_W - 58
        ax.add_patch(Rectangle((x0, y + 13), track, 24, facecolor="#f1f3f5", edgecolor="none"))
        if value is None:
            text(ax, x0 + 7, y + 25, f"{sub}: not yet", 15, color="#adb5bd", fontfamily=NARROW)
        else:
            ax.add_patch(Rectangle((x0, y + 13), track * value / 100, 24, facecolor="#0072b2", edgecolor="none"))
            text(ax, x0 + 7, y + 25, sub, 15, color="#ffffff", fontfamily=NARROW)
            text(ax, x0 + PANEL_W, y + 25, f"{value:.0f} %", 16, color=INK, ha="right", fontweight="bold")
        y += 78


def header(ax, now, start, end, night):
    text(ax, 24, 30, now.strftime("%a %d %b, UTC"), 15, color=MUTED)
    text(ax, 24, 72, now.strftime("%H:%M"), 42, fontweight="bold")
    seen = [(s, c) for s, c in CAPTIONS if t(s) <= now]
    if seen:
        stamp, caption = seen[-1]
        text(ax, 220, 30, f"latest merge, {stamp[6:]}", 15, color=MUTED)
        fit(ax, caption, (220, 70), 820, 24)
    else:
        text(ax, 220, 70, "an empty repository", 24, color=MUTED)
    tiles = [state_at(steps, now)[0] for _, items in COLUMNS for _, steps in items]
    text(ax, 1256, 30, "capabilities", 15, color=MUTED, ha="right")
    text(ax, 1256, 70, f"{tiles.count(DONE)} of {len(tiles)} green", 24, ha="right", fontweight="bold")
    span = (end - start).total_seconds()
    pos = lambda when: 24 + 1232 * (when - start).total_seconds() / span  # noqa: E731
    ax.add_patch(Rectangle((24, 98), 1232, 6, facecolor="#e9ecef", edgecolor="none"))
    ax.add_patch(Rectangle((24, 98), pos(now) - 24, 6, facecolor="#0072b2", edgecolor="none"))
    left, right = pos(night[0]), pos(night[1])
    ax.add_patch(Rectangle((left, 98), right - left, 6, facecolor="#adb5bd", edgecolor="none"))


def card(ax, title, sub):
    """A full-frame card that hides the board (the night)."""
    ax.add_patch(Rectangle((0, 0), 1280, 720, facecolor=BG, alpha=0.9, edgecolor="none", zorder=10))
    text(ax, 640, 330, title, 46, ha="center", fontweight="bold", zorder=11)
    text(ax, 640, 400, sub, 20, ha="center", color="#495057", zorder=11)


def banner(ax, title, sub):
    """The end title in place of the header, so the final board stays visible below it."""
    ax.add_patch(Rectangle((0, 0), 1280, 110, facecolor=BG, edgecolor="none", zorder=10))
    text(ax, 640, 48, title, 34, ha="center", fontweight="bold", zorder=11)
    text(ax, 640, 88, sub, 17, ha="center", color="#495057", zorder=11)


def frame(fig, now, parity_table, timeline, overlay=None):
    """Clear `fig` and draw the state at `now`; `overlay` = (style, title, subtitle), where
    style "card" covers the frame and "banner" replaces only the header."""
    fig.clear()
    ax = fig.add_axes((0, 0, 1, 1))
    ax.set_xlim(0, 1280)
    ax.set_ylim(720, 0)
    ax.axis("off")
    header(ax, now, *timeline)
    checklist(ax, now)
    legend(ax)
    parity(ax, parity_table)
    gauges(ax, now)
    if overlay:
        style, title, sub = overlay
        (banner if style == "banner" else card)(ax, title, sub)

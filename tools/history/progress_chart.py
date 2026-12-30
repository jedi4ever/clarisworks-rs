"""Draw docs/media/progress.svg: the project's measurements over time, with milestones.

Usage: uv run --with matplotlib tools/history/progress_chart.py [OUT.svg]

Top: the milestones. Middle: the first two rulers (libmwaw's text, AppleWorks's saved page-1
preview). Bottom: words in place against AppleWorks's own print, one line per document kind.
The numbers are the ones in docs/HISTORY.md (each from a merge into main, measured then);
times are UTC. Private-set series are counts only.
"""

import sys
from datetime import datetime

import matplotlib as mpl

mpl.use("svg")
import matplotlib.dates as mdates  # noqa: E402
import matplotlib.pyplot as plt  # noqa: E402

mpl.rcParams["svg.fonttype"] = "none"  # keep text as text in the SVG
mpl.rcParams["font.size"] = 9


def t(stamp: str) -> datetime:
    """'12-29 09:36' -> a datetime in 2026."""
    return datetime.strptime("2026-" + stamp, "%Y-%m-%d %H:%M")


START, LAST, END = t("12-29 09:00"), t("12-30 10:30"), t("12-30 10:40")

# (label, colour, [(time, percent)])
DAY_ONE = [
    (
        "Text like libmwaw's (346 public files)",
        "#7a7a7a",
        [
            ("12-29 09:36", 46.0),
            ("12-29 10:35", 56.9),
            ("12-29 10:45", 58.4),
            ("12-29 10:59", 72.0),
            ("12-29 11:31", 82.9),
            ("12-29 13:43", 86.1),
        ],
    ),
    (
        "Page 1 like the saved preview (your 1,364 files)",
        "#6741d9",
        [
            ("12-29 11:59", 26.6),
            ("12-29 12:08", 65.5),
            ("12-29 12:58", 82.7),
            ("12-29 13:57", 87.9),
            ("12-29 14:36", 88.6),
            ("12-29 16:20", 88.7),
            ("12-29 17:35", 89.9),
        ],
    ),
]

PRINT = [
    (
        "Your documents (800, word processing)",
        "#2b9348",
        [("12-30 00:15", 77.5), ("12-30 02:06", 97.8), ("12-30 08:10", 98.0)],
    ),
    ("Word processing (151)", "#1c7ed6", [("12-29 21:50", 97.0), ("12-30 02:06", 97.3)]),
    (
        "Drawings (95)",
        "#e8590c",
        [("12-29 21:50", 65.0), ("12-30 02:06", 91.6), ("12-30 08:10", 92.8), ("12-30 08:24", 96.3)],
    ),
    ("Databases (44)", "#c2255c", [("12-29 21:50", 23.0), ("12-30 02:06", 25.9), ("12-30 10:04", 95.5)]),
    ("Spreadsheets (50)", "#f08c00", [("12-29 21:50", 22.0), ("12-30 02:06", 25.7), ("12-30 08:20", 82.2)]),
]

MILESTONES = [
    ("12-29 09:36", "first commit"),
    ("12-29 10:50", "PDF renderer"),
    ("12-29 11:59", "thumbnail check"),
    ("12-29 13:57", "font metrics"),
    ("12-29 17:16", "web viewer"),
    ("12-29 21:50", "AppleWorks emulator"),
    ("12-30 02:06", "ruler fixed"),
    ("12-30 07:23", "desktop app"),
    ("12-30 08:22", "sheets + drawings"),
    ("12-30 10:04", "databases"),
]


def spread(values: list[float], gap: float, low: float) -> list[float]:
    """Label heights near `values`, at least `gap` apart and not below `low`."""
    order = sorted(range(len(values)), key=lambda i: values[i], reverse=True)
    placed = [0.0] * len(values)
    y = float("inf")
    for i in order:
        y = min(values[i], y)
        placed[i] = y
        y -= gap
    shift = low - min(placed)
    return [p + shift for p in placed] if shift > 0 else placed


def draw(ax, series, until: datetime | None) -> None:
    """Step lines with a dot at each measurement and a name label at the right end."""
    ends = []
    for label, colour, points in series:
        xs = [t(s) for s, _ in points]
        ys = [p for _, p in points]
        last = until or xs[-1]
        ax.step([*xs, last], [*ys, ys[-1]], where="post", color=colour, linewidth=2.2)
        ax.plot(xs, ys, "o", color=colour, markersize=4.5)
        ends.append((last, ys[-1], label, colour))
    heights = spread([e[1] for e in ends], gap=7, low=4)
    for (x, y, label, colour), label_y in zip(ends, heights, strict=True):
        ax.annotate(
            f"{label}: {y:.0f} %",
            (x, y),
            xytext=(mdates.date2num(x) + 0.012, label_y),
            ha="left",
            va="center",
            color=colour,
            fontweight="bold",
            fontsize=8.5,
            annotation_clip=False,
            arrowprops={"arrowstyle": "-", "color": colour, "linewidth": 0.6, "shrinkA": 0, "shrinkB": 2},
        )


def main(out: str) -> None:
    fig, (strip, top, bottom) = plt.subplots(
        3, 1, figsize=(12, 8.4), dpi=100, sharex=True, gridspec_kw={"height_ratios": [1.25, 2.2, 3.4]}
    )
    for ax in (strip, top, bottom):
        for stamp, _ in MILESTONES:
            ax.axvline(t(stamp), color="#d0d0d0", linewidth=0.8, linestyle="--", zorder=0)
        for side in ("top", "right"):
            ax.spines[side].set_visible(False)
    strip.set_ylim(0, 1)
    strip.axis("off")
    for stamp, label in MILESTONES:
        strip.text(t(stamp), 0.03, label, rotation=90, ha="center", va="bottom", fontsize=8.5, color="#444444")
    fig.suptitle(
        "clarisworks-rs in 25 hours: three rulers, each stricter than the last", fontsize=12, x=0.06, ha="left"
    )

    draw(top, DAY_ONE, until=t("12-29 18:30"))
    top.set_ylabel("percent of files")
    top.set_title("Day one: against libmwaw, then against AppleWorks's saved thumbnails", fontsize=10, loc="left")

    draw(bottom, PRINT, until=LAST)
    bottom.set_ylabel("percent of words")
    bottom.set_title(
        "From the night on: words in the same place as in AppleWorks's own print (public files by kind, and yours)",
        fontsize=10,
        loc="left",
    )
    bottom.text(t("12-29 12:00"), 50, "AppleWorks prints not available yet", color="#999999", fontsize=9)

    for ax in (top, bottom):
        ax.set_ylim(0, 105)
        ax.set_yticks(range(0, 101, 20))
        ax.grid(axis="y", color="#eeeeee")
    bottom.set_xlim(START, END)
    bottom.xaxis.set_major_locator(mdates.HourLocator(byhour=range(0, 24, 3)))
    bottom.xaxis.set_major_formatter(mdates.DateFormatter("%d %b\n%H:%M"))
    fig.subplots_adjust(left=0.06, right=0.73, top=0.91, bottom=0.08, hspace=0.3)
    fig.savefig(out, metadata={"Date": None})


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "docs/media/progress.svg")

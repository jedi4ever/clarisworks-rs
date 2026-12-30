"""Draw docs/media/progress.svg: the project's measurements over time, with milestones.

Usage: uv run --with matplotlib tools/history/progress_chart.py [OUT.svg]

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


def t(stamp: str) -> datetime:
    """'12-29 09:36' -> a datetime in 2026."""
    return datetime.strptime("2026-" + stamp, "%Y-%m-%d %H:%M")


END = t("12-30 10:30")

# (label, colour, total, [(time, count)]) -- the line holds its last value until END.
SERIES = [
    (
        "Text like libmwaw's (346 public files)",
        "#8a8a8a",
        346,
        [
            ("12-29 09:36", 159),
            ("12-29 10:35", 197),
            ("12-29 10:45", 202),
            ("12-29 10:59", 249),
            ("12-29 11:31", 287),
            ("12-29 13:43", 298),
        ],
    ),
    (
        "Page 1 like AppleWorks's saved preview (1,364 private files)",
        "#2f6fdf",
        1364,
        [
            ("12-29 11:59", 363),
            ("12-29 12:08", 894),
            ("12-29 12:58", 1128),
            ("12-29 13:57", 1199),
            ("12-29 14:36", 1208),
            ("12-29 16:20", 1210),
            ("12-29 17:33", 1222),
            ("12-29 17:35", 1226),
        ],
    ),
    (
        "Same page count as AppleWorks's print (341 public files)",
        "#e8590c",
        341,
        [("12-29 21:50", 260), ("12-30 08:20", 274), ("12-30 08:24", 301), ("12-30 10:04", 337)],
    ),
    (
        "Words in place in AppleWorks's print (800 private files, % of words)",
        "#2b9348",
        1000,
        [("12-30 00:15", 775), ("12-30 02:06", 978), ("12-30 08:10", 980)],
    ),
]

MILESTONES = [
    ("12-29 09:36", "first commit"),
    ("12-29 10:50", "PDF renderer"),
    ("12-29 11:59", "thumbnail check"),
    ("12-29 17:16", "web viewer"),
    ("12-29 21:50", "AppleWorks in an emulator"),
    ("12-30 02:06", "ruler fixed"),
    ("12-30 07:23", "desktop app"),
    ("12-30 08:20", "sheets, drawings"),
    ("12-30 10:04", "databases"),
]


def main(out: str) -> None:
    fig, ax = plt.subplots(figsize=(11, 5.6), dpi=100)
    for i, (stamp, label) in enumerate(MILESTONES):
        x = t(stamp)
        ax.axvline(x, color="#c8c8c8", linewidth=0.8, linestyle="--", zorder=0)
        ax.text(x, 101.5 + (i % 2) * 4.5, label, rotation=0, fontsize=8, ha="center", va="bottom", color="#555555")
    for label, colour, total, points in SERIES:
        xs = [t(s) for s, _ in points] + [END]
        ys = [100 * n / total for _, n in points]
        ys.append(ys[-1])
        ax.step(xs, ys, where="post", color=colour, linewidth=2.2, label=label)
        ax.plot(xs[:-1], ys[:-1], "o", color=colour, markersize=4)
        nudge = {"#e8590c": 6, "#2b9348": -6}.get(colour, 0)  # 99 % and 98 % sit close
        ax.annotate(
            f"{ys[-1]:.0f} %",
            (END, ys[-1]),
            xytext=(4, nudge),
            textcoords="offset points",
            va="center",
            fontsize=8.5,
            color=colour,
            fontweight="bold",
        )
    ax.set_ylim(0, 112)
    ax.set_yticks(range(0, 101, 20))
    ax.set_ylabel("percent")
    ax.set_xlim(t("12-29 09:00"), END)
    ax.xaxis.set_major_locator(mdates.HourLocator(byhour=range(0, 24, 3)))
    ax.xaxis.set_major_formatter(mdates.DateFormatter("%d %b\n%H:%M"))
    ax.grid(axis="y", color="#eeeeee")
    for side in ("top", "right"):
        ax.spines[side].set_visible(False)
    ax.legend(loc="lower right", fontsize=8.5, frameon=False)
    ax.set_title(
        "clarisworks-rs: 25 hours, measured against libmwaw, thumbnails and AppleWorks itself", fontsize=11, pad=34
    )
    fig.tight_layout()
    fig.savefig(out, metadata={"Date": None})


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "docs/media/progress.svg")

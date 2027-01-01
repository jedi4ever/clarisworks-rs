"""Draw docs/media/progress.svg: the project's measurements over time, with milestones.

Usage: uv run --with matplotlib tools/history/progress_chart.py [OUT.svg]

Top: the milestones. Middle: the first two rulers (libmwaw's text, AppleWorks's saved page-1
preview). Bottom: words in place against AppleWorks's own print, one line per document kind.
The numbers live in tools/history/data.py (shared with the timelapse).
"""

import sys
from datetime import datetime, timedelta

import matplotlib as mpl
from data import DAY_ONE, MILESTONES, PRINT, t  # tools/history/data.py

mpl.use("svg")
import matplotlib.dates as mdates  # noqa: E402
import matplotlib.pyplot as plt  # noqa: E402

mpl.rcParams["svg.fonttype"] = "none"  # keep text as text in the SVG
mpl.rcParams["font.size"] = 9


FIRST = t("12-29 09:36")  # the first commit
# The chart ends just after the last measurement or milestone in docs/history.
LAST = max(t(at) for _, _, points in PRINT for at, _ in points)
LAST = max(LAST, *(t(at) for at, _ in MILESTONES)) + timedelta(minutes=20)
START, END = t("12-29 09:00"), LAST + timedelta(minutes=10)
HOURS = round((LAST - FIRST).total_seconds() / 3600)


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
            bbox={"boxstyle": "square,pad=0.1", "facecolor": "white", "edgecolor": "none"},
            arrowprops={
                "arrowstyle": "-",
                "color": colour,
                "linewidth": 0.6,
                "shrinkA": 0,
                "shrinkB": 0,
                # The leader ends at the label's left middle, so it never runs through other labels.
                "relpos": (0, 0.5),
            },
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
        f"clarisworks-rs in {HOURS} hours: three rulers, each stricter than the last", fontsize=12, x=0.06, ha="left"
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
    bottom.xaxis.set_major_locator(mdates.HourLocator(byhour=range(0, 24, 6)))
    bottom.xaxis.set_major_formatter(mdates.DateFormatter("%d %b\n%H:%M"))
    fig.subplots_adjust(left=0.06, right=0.73, top=0.91, bottom=0.08, hspace=0.3)
    fig.savefig(out, metadata={"Date": None})


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "docs/media/progress.svg")

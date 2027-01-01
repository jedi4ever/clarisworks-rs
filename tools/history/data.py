"""The project's measurements over time, loaded from docs/history/measurements.toml.

One source for the progress chart and the timelapse. Edit the TOML file, not this module.
The numbers are the ones in docs/HISTORY.md (each from a merge into main, measured then);
times are UTC. Private-set series are counts only.
"""

from datetime import datetime

from capabilities import load, stamp


def t(when: str) -> datetime:
    """'12-29 09:36' -> a datetime in 2026; '2027-01-01 12:09' keeps its own year."""
    if len(when) > len("12-29 09:36"):
        return datetime.strptime(when, "%Y-%m-%d %H:%M")
    return datetime.strptime("2026-" + when, "%Y-%m-%d %H:%M")


def _series(rows: list[dict]) -> list[tuple[str, str, list[tuple[str, float]]]]:
    return [(r["label"], r["colour"], [(stamp(p["at"]), p["percent"]) for p in r["points"]]) for r in rows]


_DATA = load("measurements")
# (label, colour, [(time, percent)])
DAY_ONE = _series(_DATA["day_one"])
PRINT = _series(_DATA["print"])
# Public files with AppleWorks's own page count, in percent.
PUBLIC_PAGES = [(stamp(r["at"]), r["matching"] / r["of"] * 100) for r in _DATA["public_pages"]]
MILESTONES = [(stamp(r["at"]), r["label"]) for r in _DATA["milestone"]]


def value_at(points: list[tuple[str, float]], when: datetime) -> float | None:
    """The series' value at `when` (the last measurement before it), None before the first."""
    seen = [v for at, v in points if t(at) <= when]
    return seen[-1] if seen else None

"""The project's measurements over time: one source for the progress chart and the timelapse.

The numbers are the ones in docs/HISTORY.md (each from a merge into main, measured then);
times are UTC. Private-set series are counts only.
"""

from datetime import datetime


def t(stamp: str) -> datetime:
    """'12-29 09:36' -> a datetime in 2026."""
    return datetime.strptime("2026-" + stamp, "%Y-%m-%d %H:%M")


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

# Public files (340 scored: 151 + 95 + 50 + 44) with AppleWorks's own page count, in percent
# (148 + 68 + 35 + 8 = 259 at first; sheets 49, drawings 95, databases 44 later).
PUBLIC_PAGES = [
    ("12-29 21:50", 259 / 340 * 100),
    ("12-30 08:20", 273 / 340 * 100),
    ("12-30 08:24", 300 / 340 * 100),
    ("12-30 10:04", 336 / 340 * 100),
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


def value_at(points: list[tuple[str, float]], when: datetime) -> float | None:
    """The series' value at `when` (the last measurement before it), None before the first."""
    seen = [v for stamp, v in points if t(stamp) <= when]
    return seen[-1] if seen else None

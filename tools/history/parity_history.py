"""The libmwaw parity table's Ours column at every commit of docs/learnings/libmwaw-parity.md.

`history()` returns [(commit time, [status per feature row])], oldest first, with the rows in
the order of the latest version (a row is matched by its feature name; rows added later are
None before they existed). Statuses: done, partial, missing, na.
"""

import difflib
import subprocess
from datetime import datetime
from pathlib import Path

DOC = "docs/learnings/libmwaw-parity.md"
REPO = Path(__file__).resolve().parents[2]


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=REPO, capture_output=True, text=True, encoding="utf-8", check=True).stdout


def status(ours: str) -> str:
    """Map an Ours cell to a colour class: done / ours better green, missing red, n/a grey,
    partial and work handed to a branch (graphics2, ...) amber."""
    word = ours.replace("*", "").strip().lower()
    if word.startswith(("done", "ours better", "fonts done")):
        return "done"
    if word.startswith("missing"):
        return "missing"
    if word.startswith("n/a"):
        return "na"
    return "partial"


def rows(text: str) -> list[tuple[str, str]]:
    """(feature, status) for each row of the table headed `| Feature | libmwaw |`."""
    out, inside = [], False
    for line in text.splitlines():
        if line.startswith("| Feature | libmwaw"):
            inside = True
        elif inside and line.startswith("|") and not line.startswith("|---"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) >= 5:
                out.append((cells[0], status(cells[3])))
    return out


def history() -> list[tuple[datetime, list[str | None]]]:
    log = git("log", "--reverse", "--format=%H %cd", "--date=format-local:%Y-%m-%d %H:%M", "--", DOC)
    versions = []
    for line in log.splitlines():
        sha, stamp = line.split(" ", 1)
        when = datetime.strptime(stamp, "%Y-%m-%d %H:%M")
        versions.append((when, rows(git("show", f"{sha}:{DOC}"))))
    names = [name for name, _ in versions[-1][1]]
    out = []
    for when, version in versions:
        by_name = dict(version)
        statuses: list[str | None] = []
        for name in names:
            match = difflib.get_close_matches(name, by_name, n=1, cutoff=0.8)
            statuses.append(by_name[match[0]] if match else None)
        out.append((when, statuses))
    return out


def at(series: list[tuple[datetime, list[str | None]]], when: datetime) -> list[str | None] | None:
    """The table as it stood at `when`, None before the inventory existed."""
    seen = [statuses for stamp, statuses in series if stamp <= when]
    return seen[-1] if seen else None

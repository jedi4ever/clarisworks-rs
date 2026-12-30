#!/usr/bin/env python3
"""The moment AppleWorks printed a document, from its PostScript's %%CreationDate, as CWK_NOW.

LaserWriter 8 writes `%%CreationDate: (8:13 PM Tuesday, December 29, 2026)`; AppleWorks's date
fields print that moment (docs/format/text-tokens.md), so compare.sh renders ours with it and
a printed date is no word miss.

  print_time.py DOC.ps      prints 2026-12-29T20:13:00, or nothing without a date
"""

import datetime
import re
import sys
from pathlib import Path

CREATION = re.compile(rb"%%CreationDate:\s*\((\d{1,2}):(\d{2}) (AM|PM) \w+, (\w+) (\d{1,2}), (\d{4})\)")


def print_time(header: bytes) -> str | None:
    """CWK_NOW for a PostScript header, or None when it carries no LaserWriter date."""
    match = CREATION.search(header)
    if not match:
        return None
    hour, minute, half, month, day, year = (part.decode("ascii") for part in match.groups())
    try:
        when = datetime.datetime.strptime(f"{month} {day} {year} {hour}:{minute} {half}", "%B %d %Y %I:%M %p")
    except ValueError:
        return None
    return when.strftime("%Y-%m-%dT%H:%M:%S")


def main() -> None:
    """Entry point."""
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    path = Path(sys.argv[1])
    found = print_time(path.read_bytes()[:8192]) if path.exists() else None
    if found:
        print(found)


if __name__ == "__main__":
    main()

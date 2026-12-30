#!/usr/bin/env python3
"""Line and region coverage per crate from a cargo-llvm-cov JSON export (ADR 0054).

`make code-coverage` writes the export (`cargo llvm-cov --json`) and runs
this script with `--baseline reports/code-coverage-baseline.txt`: it prints a table per
crate and fails when a crate's line or region coverage falls more than the tolerance below
its baseline, so coverage cannot drop unnoticed. `--write-baseline` stores the current
numbers (after adding tests, to raise the bar). Only the standard library is used.
"""

import argparse
import json
import sys
from pathlib import Path

from coverage_counts import Coverage, by_crate

# Percentage points a crate may fall below its baseline: compiler versions map a few lines
# differently, and the public corpus may gain or lose a file between fetches.
TOLERANCE = 0.1
LIBRARY_CRATES = ("clarisworks", "clarisworks-render", "cwk-cli")


def format_baseline(crates: dict[str, Coverage]) -> str:
    lines = [
        "# Line and region coverage per crate, in percent (make code-coverage, ADR 0054).",
        "# Measured with the public corpus present; `make code-coverage-bless` rewrites it.",
        "# crate lines regions",
    ]
    for name in sorted(crates):
        crate = crates[name]
        lines.append(f"{name} {crate.line_percent:.2f} {crate.region_percent:.2f}")
    return "\n".join(lines) + "\n"


def parse_baseline(text: str) -> dict[str, tuple[float, float]]:
    baseline = {}
    for line in text.splitlines():
        if line.strip() and not line.startswith("#"):
            name, lines, regions = line.split()
            baseline[name] = (float(lines), float(regions))
    return baseline


def check(
    crates: dict[str, Coverage], baseline: dict[str, tuple[float, float]], tolerance: float = TOLERANCE
) -> list[str]:
    """What fell below the baseline (beyond `tolerance` points), crate by crate."""
    problems = []
    for name in sorted(baseline):
        lines, regions = baseline[name]
        crate = crates.get(name)
        if crate is None:
            problems.append(f"{name}: not measured")
            continue
        for what, now, then in (("lines", crate.line_percent, lines), ("regions", crate.region_percent, regions)):
            if now < then - tolerance:
                problems.append(f"{name}: {what} {now:.2f} % < baseline {then:.2f} %")
    return problems


def summary_line(crates: dict[str, Coverage]) -> str:
    """One line for the README: line coverage of the library crates and the CLI."""
    parts = [f"{name} {crates[name].line_percent:.1f} %" for name in LIBRARY_CRATES if name in crates]
    return "Code coverage (lines): " + ", ".join(parts)


def table(crates: dict[str, Coverage]) -> str:
    rows = [f"{'crate':<20} {'lines':>16} {'%':>7} {'regions':>16} {'%':>7}"]
    for name in sorted(crates):
        c = crates[name]
        lines = f"{c.lines_covered}/{c.lines}"
        regions = f"{c.regions_covered}/{c.regions}"
        rows.append(f"{name:<20} {lines:>16} {c.line_percent:>7.2f} {regions:>16} {c.region_percent:>7.2f}")
    return "\n".join(rows)


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("report", type=Path, help="cargo llvm-cov --json output")
    parser.add_argument("--baseline", type=Path, help="fail when a crate drops below this baseline")
    parser.add_argument("--write-baseline", type=Path, help="store the current numbers as the baseline")
    parser.add_argument("--tolerance", type=float, default=TOLERANCE, help="allowed drop in points")
    args = parser.parse_args(argv)
    crates = by_crate(json.loads(args.report.read_text()))
    print(table(crates))
    print(summary_line(crates))
    if args.write_baseline:
        args.write_baseline.write_text(format_baseline(crates))
        print(f"wrote {args.write_baseline}")
    if args.baseline:
        problems = check(crates, parse_baseline(args.baseline.read_text()), args.tolerance)
        for problem in problems:
            print(f"coverage dropped: {problem}", file=sys.stderr)
        if problems:
            print("add tests, or rewrite the baseline when the drop is intended (ADR 0054)", file=sys.stderr)
            return 1
        print(f"coverage at or above {args.baseline} (tolerance {args.tolerance} points)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

"""Line and region counts per crate from a cargo-llvm-cov JSON export (ADR 0054).

A library is compiled twice for its tests: once with its own unit tests (`cfg(test)`) and
once as the dependency of its integration tests. llvm-cov's summary keeps the two copies of
a function apart and reports the better one, so a line only the unit tests reach counts as
missed. Here a line or region is covered when any test binary runs it, as `llvm-cov show`
and `--show-missing-lines` show it: lines from the export's merged per-file segments (the
rule of LLVM's `LineCoverageStats`), regions from the code regions of every function copy.
"""

import re
from dataclasses import dataclass

CRATE = re.compile(r"/crates/([^/]+)/")
CODE_REGION = 0


@dataclass(frozen=True)
class Coverage:
    """Counts of one crate: lines and regions, all and covered."""

    lines: int
    lines_covered: int
    regions: int
    regions_covered: int

    @property
    def line_percent(self) -> float:
        return percent(self.lines_covered, self.lines)

    @property
    def region_percent(self) -> float:
        return percent(self.regions_covered, self.regions)


def percent(covered: int, count: int) -> float:
    return 100.0 * covered / count if count else 100.0


def line_counts(segments: list) -> tuple[int, int]:
    """(mapped, covered) lines of one file. A segment is [line, column, count, has_count,
    is_region_entry, is_gap_region]; a line is mapped when a counted region starts on it or
    a counted segment runs into it, and covered when the largest such count is not zero."""
    by_line: dict[int, list] = {}
    for segment in sorted(segments, key=lambda s: (s[0], s[1])):
        by_line.setdefault(segment[0], []).append(segment)
    mapped = covered = 0
    wrapped = None
    for line in range(min(by_line, default=1), max(by_line, default=0) + 1):
        starts = by_line.get(line, [])
        entries = [s for s in starts if s[3] and s[4] and not s[5]]
        skipped = bool(starts) and not starts[0][3] and starts[0][4]
        is_mapped = not skipped and (bool(wrapped and wrapped[3]) or bool(entries))
        is_mapped |= any(s[4] and s[3] for s in starts)
        if is_mapped:
            count = wrapped[2] if wrapped else 0
            count = max([count] + [s[2] for s in entries])
            mapped += 1
            covered += count > 0
        if starts:
            wrapped = starts[-1]
    return mapped, covered


def region_counts(functions: list, crate_of) -> dict[str, list[int]]:
    """Code regions per crate, each source span counted once: covered when any copy of
    its function ran it. `crate_of` maps a file name to its crate (or `None`)."""
    spans: dict[tuple, bool] = {}
    for function in functions:
        for region in function["regions"]:
            start_line, start_col, end_line, end_col, count, file_id = region[:6]
            if region[7] != CODE_REGION:
                continue
            key = (function["filenames"][file_id], start_line, start_col, end_line, end_col)
            spans[key] = spans.get(key, False) or count > 0
    totals: dict[str, list[int]] = {}
    for (filename, *_), ran in spans.items():
        name = crate_of(filename)
        if name:
            counts = totals.setdefault(name, [0, 0])
            counts[0] += 1
            counts[1] += ran
    return totals


def crate_of(filename: str) -> str | None:
    match = CRATE.search(filename)
    return match.group(1) if match else None


def by_crate(export: dict) -> dict[str, Coverage]:
    """Line and region coverage of every `crates/<name>/` in the export; other files
    (dependencies, the standard library) are left out."""
    lines: dict[str, list[int]] = {}
    regions: dict[str, list[int]] = {}
    for data in export["data"]:
        # Functions also name the files the export leaves out (`--ignore-filename-regex`).
        kept = {file["filename"] for file in data["files"]}

        def kept_crate(filename: str, kept: set = kept) -> str | None:
            return crate_of(filename) if filename in kept else None

        for file in data["files"]:
            name = crate_of(file["filename"])
            if name:
                mapped, covered = line_counts(file["segments"])
                counts = lines.setdefault(name, [0, 0])
                counts[0] += mapped
                counts[1] += covered
        for name, (count, covered) in region_counts(data["functions"], kept_crate).items():
            counts = regions.setdefault(name, [0, 0])
            counts[0] += count
            counts[1] += covered
    return {name: Coverage(counts[0], counts[1], *regions.get(name, [0, 0])) for name, counts in lines.items()}

"""Markdown tables for the coverage report."""

from collections import defaultdict


def percent(part: int, whole: int) -> str:
    return f"{100 * part / whole:.1f}%" if whole else "-"


def file_rows(files: list) -> list[str]:
    """Totals per generation, then the 25 least-explained files."""
    by_generation = defaultdict(lambda: [0, 0, 0, 0, 0])
    for _, generation, size, dump in files:
        totals = by_generation[generation]
        totals[0] += 1
        totals[1] += size
        totals[2] += dump.explained_bytes()
        totals[3] += dump.skipped
        totals[4] += dump.unexplained_bytes()
    rows = [
        "## By generation",
        "",
        "| Generation byte | Files | Bytes | Explained | Bulk data (skipped) | Unexplained | Not in dump |",
        "|---|---|---|---|---|---|---|",
    ]
    for generation, (count, size, explained, skipped, unexplained) in sorted(by_generation.items()):
        rows.append(
            f"| {generation} | {count} | {size} | {percent(explained, size)} | "
            f"{percent(skipped, size)} | {percent(unexplained, size)} | "
            f"{percent(size - explained - skipped - unexplained, size)} |"
        )
    rows += [
        "",
        '"Not in dump" is bytes the dump does not print: mostly text payloads, which libmwaw',
        "annotates as `TextContent` notes without hex.",
        "",
        "## Least explained files",
        "",
        "| File | Bytes | Explained | Unexplained |",
        "|---|---|---|---|",
    ]
    ranked = sorted(files, key=lambda f: f[3].explained_bytes() + f[3].skipped - f[2])
    for name, _, size, dump in ranked[:25]:
        rows.append(
            f"| {name.replace('|', '/')} | {size} | {percent(dump.explained_bytes() + dump.skipped, size)} "
            f"| {percent(dump.unexplained_bytes(), size)} |"
        )
    return rows


def zone_rows(zones: dict) -> list[str]:
    """Zone types ranked by fields libmwaw names only generically."""
    rows = [
        "## Zone types by unknown fields",
        "",
        "Unknown fields are values libmwaw prints as `f0=`, `g1=`, `unkn=`, `name?=` or `###`.",
        "",
        "| Zone | Lines | Bytes | Unknown fields |",
        "|---|---|---|---|",
    ]
    for name, (lines, size, unknown) in sorted(zones.items(), key=lambda z: -z[1][2])[:40]:
        rows.append(f"| {name.replace('|', '/')} | {lines} | {size} | {unknown} |")
    return rows

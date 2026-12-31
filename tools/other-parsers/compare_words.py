#!/usr/bin/env python3
"""Word-level comparison of our text with other tools' text, per file (counts only).

Usage: tools/other-parsers/compare_words.py OUT_DIR [--list TOOL]

OUT_DIR is what run_oracles.sh wrote. For every tool (libmwaw's mwaw2text, AbiWord's
ClarisWorks plugin, teacurran/appleworks-parser) and file it counts the words the tool prints
that `cwk text` lacks and the other way round (multisets of lower-cased \\w+ tokens, so order
and layout do not count). Prints one summary line per tool; --list TOOL prints the files where
that tool has words we lack, worst first, with the counts (never the words: some sets are
private).
"""

import collections
import re
import sys
from pathlib import Path

WORD = re.compile(r"\w+", re.UNICODE)
TOOLS = ("mwaw", "abiword", "teacurran")


def words(text: str) -> collections.Counter:
    return collections.Counter(w.lower() for w in WORD.findall(text))


def teacurran_text(log: str) -> str:
    """The parser's -p log prints each text block between these two marker lines."""
    keep, out = False, []
    for line in log.splitlines():
        if "content block:" in line:
            keep = True
            continue
        if line.startswith("content ends at"):
            keep = False
            continue
        if keep:
            out.append(line)
    return "\n".join(out)


def tool_text(out: Path, tool: str, name: str) -> str | None:
    suffix = ".log" if tool == "teacurran" else ".txt"
    path = out / tool / f"{name}{suffix}"
    if not path.is_file():
        return None
    text = path.read_text(encoding="utf-8", errors="replace")
    return teacurran_text(text) if tool == "teacurran" else text


Row = tuple[str, int, int, int, int, int, bool]


def compare(out: Path, tool: str) -> list[Row]:
    """Rows: file, tool words, our words, words only the tool has, words only we have, words
    only the tool has that libmwaw prints too (a second reader agrees they are text), and
    whether the tool's output holds NUL bytes (a raw dump of the file, not text)."""
    rows = []
    for ours_path in sorted((out / "cwk").glob("*.txt")):
        name = ours_path.name.removesuffix(".txt")
        theirs = tool_text(out, tool, name)
        if theirs is None:
            continue
        a = words(theirs)
        b = words(ours_path.read_text(encoding="utf-8", errors="replace"))
        mwaw = words(tool_text(out, "mwaw", name) or "")
        rows.append(
            (
                name,
                sum(a.values()),
                sum(b.values()),
                sum((a - b).values()),
                sum((b - a).values()),
                sum(((a - b) & (mwaw - b)).values()),
                "\x00" in theirs,
            )
        )
    return rows


def summary(tool: str, rows: list[Row]) -> str:
    read = [r for r in rows if r[1] > 0]
    theirs_more = [r for r in read if r[3] > 0]
    ours_empty = [r for r in read if r[2] == 0]
    total = sum(r[1] for r in read)
    missing = sum(r[3] for r in read)
    extra = sum(r[4] for r in rows)
    confirmed = [r for r in read if r[5] > 0]
    dumps = sum(1 for r in rows if r[6])
    return (
        f"{tool}: {len(rows)} files, {len(read)} with words, {dumps} raw dumps; words {total}, "
        f"not in ours {missing} ({missing / max(total, 1):.1%}) in {len(theirs_more)} files, "
        f"also in libmwaw's {sum(r[5] for r in confirmed)} in {len(confirmed)} files; "
        f"ours empty where it has words: {len(ours_empty)}; words only ours: {extra}"
    )


def main() -> int:
    out = Path(sys.argv[1])
    listing = sys.argv[3] if len(sys.argv) > 3 and sys.argv[2] == "--list" else None
    for tool in TOOLS:
        rows = compare(out, tool)
        print(summary(tool, rows))
        if tool == listing:
            for name, theirs, ours, only_theirs, only_ours, agreed, dump in sorted(rows, key=lambda r: -r[3]):
                if only_theirs:
                    note = " raw dump" if dump else ""
                    print(
                        f"  {only_theirs:6d} of {theirs:6d} missing, {agreed} also in libmwaw's "
                        f"(ours {ours}, only ours {only_ours}){note} {name}"
                    )
    return 0


if __name__ == "__main__":
    sys.exit(main())

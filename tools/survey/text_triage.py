"""Anonymous triage of files whose text differs from libmwaw's.

Prints only numbers and character classes, never text, so it can run on
private documents: lengths, word recall both ways, where the first
difference is (as a share of the oracle) and the class of the characters
there (letter, digit, punctuation, or the code point of anything else).

Usage: python3 tools/survey/text_triage.py CWK FLAT_DIR SOURCE NAME...
"""

import collections
import pathlib
import subprocess
import sys


def normalise(text: str) -> str:
    """Whitespace removed, as the differential compares."""
    return "".join(text.split())


def char_class(c: str) -> str:
    """A class name; the code point for controls and symbols."""
    if c.isalpha():
        return "L" if c.isascii() else "Lx"
    if c.isdigit():
        return "D"
    if c.isascii() and c.isprintable():
        return "P"
    return f"U+{ord(c):04X}"


def recall(words: list[str], other: list[str]) -> float:
    """Share of `words` (as a multiset) also in `other`."""
    if not words:
        return 1.0
    common = collections.Counter(words) & collections.Counter(other)
    return sum(common.values()) / len(words)


def first_difference(ours: str, oracle: str) -> tuple[int, str, str]:
    """Index of the first differing character and both classes there."""
    at = next((i for i, (a, b) in enumerate(zip(ours, oracle, strict=False)) if a != b), min(len(ours), len(oracle)))
    mine = char_class(ours[at]) if at < len(ours) else "end"
    theirs = char_class(oracle[at]) if at < len(oracle) else "end"
    return at, mine, theirs


def odd_chars(text: str) -> str:
    """Counts of control and replacement characters."""
    odd = collections.Counter(f"U+{ord(c):04X}" for c in text if (ord(c) < 32 and c not in "\t\n\r") or c == "\ufffd")
    return ",".join(f"{k}x{v}" for k, v in odd.most_common(4)) or "-"


def triage(cwk: str, path: pathlib.Path, oracle_path: pathlib.Path) -> str:
    """One report line for a file."""
    run = subprocess.run([cwk, "text", str(path)], capture_output=True, timeout=60, check=False)
    ours = run.stdout.decode("utf-8", "replace")
    oracle = oracle_path.read_text("utf-8", "replace")
    a, b = normalise(ours), normalise(oracle)
    at, mine, theirs = first_difference(a, b)
    share = at / max(len(b), 1)
    return (
        f"len {len(a)}/{len(b)} words-recall ours-in-oracle {recall(ours.split(), oracle.split()):.2f} "
        f"oracle-in-ours {recall(oracle.split(), ours.split()):.2f} first-diff {share:.0%} "
        f"({mine} vs {theirs}) odd ours {odd_chars(ours)} oracle {odd_chars(oracle)}"
    )


def main() -> None:
    """Triage every named file."""
    cwk, flat, source = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
    for name in sys.argv[4:]:
        path = flat / "files" / source / name
        print(f"{source}/{name}: {triage(cwk, path, flat / 'oracle' / source / (name + '.txt'))}")


if __name__ == "__main__":
    main()

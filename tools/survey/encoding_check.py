"""Which encoding agrees with libmwaw's text? Counts only, no text.

For every file with an oracle, compares the multiset of non-ASCII characters
in libmwaw's `mwaw2text` output with `cwk text --encoding E` for each fixed
encoding, picks the best-agreeing one as the truth, and tallies it against
`--encoding auto`. Prints counts and the numbered names of disagreements.

Usage: python3 tools/survey/encoding_check.py CWK FLAT_DIR [SOURCE]
(FLAT_DIR holds files/SOURCE/NAME and oracle/SOURCE/NAME.txt).
"""

import collections
import pathlib
import subprocess
import sys

ENCODINGS = ("mac-roman", "windows-1252", "shift-jis")


def non_ascii(text: str) -> collections.Counter:
    """Non-ASCII characters, ignoring the replacement character."""
    return collections.Counter(c for c in text if ord(c) > 0x7F and c != "\ufffd")


def cwk_text(cwk: str, path: pathlib.Path, encoding: str) -> str:
    """`cwk text` output, empty on failure."""
    run = subprocess.run(
        [cwk, "text", "--encoding", encoding, str(path)],
        capture_output=True,
        timeout=60,
        check=False,
    )
    return run.stdout.decode("utf-8", "replace")


def agreement(oracle: collections.Counter, ours: collections.Counter) -> int:
    """Shared characters minus the ones only one side has."""
    shared = sum((oracle & ours).values())
    return shared - sum((ours - oracle).values())


def check(cwk: str, path: pathlib.Path, oracle_path: pathlib.Path) -> tuple[str, str] | None:
    """(truth, detected) for a file with non-ASCII oracle text, else None."""
    oracle = non_ascii(oracle_path.read_text("utf-8", "replace"))
    if not oracle:
        return None
    ours = {e: non_ascii(cwk_text(cwk, path, e)) for e in ENCODINGS}
    truth = max(ENCODINGS, key=lambda e: agreement(oracle, ours[e]))
    auto = non_ascii(cwk_text(cwk, path, "auto"))
    detected = next((e for e in ENCODINGS if ours[e] == auto), "?")
    return truth, detected


def main() -> None:
    """Tally truth against detection over one source."""
    cwk, flat = sys.argv[1], pathlib.Path(sys.argv[2])
    source = sys.argv[3] if len(sys.argv) > 3 else "private"
    tally: collections.Counter = collections.Counter()
    wrong = []
    for path in sorted((flat / "files" / source).iterdir()):
        oracle_path = flat / "oracle" / source / (path.name + ".txt")
        if not oracle_path.exists():
            continue
        result = check(cwk, path, oracle_path)
        if result is None:
            tally["no non-ASCII oracle text"] += 1
            continue
        tally[f"truth {result[0]} / detected {result[1]}"] += 1
        if result[0] != result[1]:
            wrong.append(f"{source}/{path.name}")
    for key, count in sorted(tally.items()):
        print(f"{count:5}  {key}")
    print("disagreements:", " ".join(wrong) or "none")


if __name__ == "__main__":
    main()

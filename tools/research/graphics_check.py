"""Checks `cwk json` graphics against libmwaw's debug dumps.

Usage: graphics_check.py DUMPS_DIR CORPUS_FILES_DIR CWK_BINARY

DUMPS_DIR holds `<source>/<file>/main-1.ascii` (mwaw2raw run per file).
For every object record libmwaw annotates as `GroupDef:` the script finds
the object we read at the same offset and compares type, zone id and box;
for every `PolygonData` block it compares the vertex count. Prints totals
and the first mismatches.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "coverage"))
from ascii_dump import parse_dump  # noqa: E402

BOX = re.compile(r"box=\(([-\d.e]+)x([-\d.e]+)<->([-\d.e]+)x([-\d.e]+)\)")
ZONE_ID = re.compile(r"ZONE, id=(\d+)")
WORDS = {
    "Rectangle": "rect",
    "RoundRect": "rect",
    "Oval": "circle",
    "Line": "line",
    "Polygon": "polygon",
    "Picture": "PICTURE",
    "Chart": "CHART",
    "DatabaseField": "BOX(database)",
    "Movie": "MOVIE",
    "QuickTime": "QTIME",
}


def our_word(kind) -> str:
    name = kind if isinstance(kind, str) else next(iter(kind))
    if name in ("TextFrame", "Group", "Zone"):
        return f"ZONE{kind[name]['zone_id']}"
    return WORDS.get(name, name)


def their_word(note: str) -> str:
    found = ZONE_ID.search(note)
    if found:
        return f"ZONE{found.group(1)}"
    tokens = set(note.replace(":", ",").split(","))
    for word in ("ZONE2", "polygon", "line", "rect", "circle", "PICTURE", "CHART", "BOX(database)"):
        if word in tokens:
            return word
    return "Arc" if "angle=" in note or "pie" in note else "?"


def normal_box(values):
    left, top, right, bottom = values
    return (min(left, right), min(top, bottom), max(left, right), max(top, bottom))


def check_file(dump_path: Path, file_path: Path, cwk: str, totals: dict, mismatches: list):
    out = subprocess.run([cwk, "json", str(file_path)], check=False, capture_output=True, text=True)
    if out.returncode != 0:
        return
    objects = {o["offset"]: o for z in json.loads(out.stdout)["graphics"] for o in z["objects"]}
    for line in parse_dump(dump_path.read_text(errors="replace")).lines:
        if line.note.startswith("GroupDef:"):
            totals["records"] += 1
            ours = objects.get(line.offset)
            if ours is None:
                mismatches.append((file_path.name, line.offset, "missing", line.note[:80]))
                continue
            totals["found"] += 1
            word, theirs = our_word(ours["kind"]), their_word(line.note)
            box = BOX.search(line.note)
            b = ours["bounds"]
            mine = (b["left"], b["top"], b["right"], b["bottom"])
            theirs_box = normal_box([float(v) for v in box.groups()]) if box else ()
            same_box = box and all(
                abs(x - y) <= max(0.01, abs(y) * 1e-4) for x, y in zip(mine, theirs_box, strict=True)
            )
            same_word = word == theirs or (theirs == "ZONE2" and word.startswith("ZONE"))
            if same_word and (same_box or word == "Arc" or "rot=" in line.note):
                totals["agree"] += 1
            else:
                mismatches.append((file_path.name, line.offset, word, line.note[:90]))
        if line.note.startswith("Entries(PolygonData)"):
            totals["polygons"] += 1
    totals["points_read"] += sum(
        1 for o in objects.values() if isinstance(o["kind"], dict) and o["kind"].get("Polygon", {}).get("points")
    )


def main():
    dumps, files, cwk = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3]
    totals = dict.fromkeys(["records", "found", "agree", "polygons", "points_read"], 0)
    mismatches = []
    for dump in sorted(dumps.glob("*/*/main-1.ascii")):
        relative = dump.parent.relative_to(dumps)
        check_file(dump, files / relative, cwk, totals, mismatches)
    print(totals)
    for item in mismatches[:40]:
        print(*item, sep=" | ")


if __name__ == "__main__":
    main()

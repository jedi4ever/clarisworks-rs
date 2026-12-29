#!/usr/bin/env python3
"""Contact sheet of preview | ours pairs, labelled with the file id and its scores.

    tools/visual/sheet.py WORK/scores.jsonl --work WORK --select worst --count 48 --out sheet.png
    tools/visual/sheet.py WORK/scores.jsonl --work WORK --ids 0155,1394 --out some.png

Sheets show document content: for private files, keep them on the machine that holds
the files.
"""

import argparse
import random
from pathlib import Path

import report
import symptoms
from PIL import Image, ImageDraw, ImageFont

CELL = 200
LABEL = 30
COLUMNS = 4


def fit(path: Path, size: int) -> Image.Image:
    cell = Image.new("RGB", (size, size), (235, 235, 235))
    if path.exists():
        with Image.open(path) as image:
            rgba = image.convert("RGBA")
            flat = Image.alpha_composite(Image.new("RGBA", rgba.size, "white"), rgba).convert("RGB")
            flat.thumbnail((size, size), Image.Resampling.LANCZOS)
            cell.paste(flat, ((size - flat.width) // 2, (size - flat.height) // 2))
    return cell


def label(record: dict) -> tuple[str, str]:
    top = f"{record['id'][:28]}  p{record.get('pages') or '-'}"
    if record.get("status") != "scored":
        return top, "no page"
    found = ",".join(f for f in report.flags(record) if f != "multi-page") or "match"
    scores = f"L{record['layout']:.2f} A{record['aspect'] or 0:.2f} "
    scores += f"ink {record['ink_preview']:.2f}/{record['ink_ours']:.2f} "
    scores += f"col {record['colour_preview']:.2f}/{record['colour_ours']:.2f}"
    return f"{top} {found}"[:48], scores


def pair(work: Path, record: dict, font, cell: int) -> Image.Image:
    tile = Image.new("RGB", (2 * cell + 6, cell + LABEL), "white")
    tile.paste(fit(work / f"{record['id']}.preview.png", cell), (0, LABEL))
    tile.paste(fit(work / f"{record['id']}.page.png", cell), (cell + 6, LABEL))
    draw = ImageDraw.Draw(tile)
    first, second = label(record)
    draw.text((2, 1), first, fill="black", font=font)
    draw.text((2, 15), second, fill=(90, 90, 90), font=font)
    return tile


def sheet(work: Path, records: list[dict], cell: int = CELL, columns: int = COLUMNS) -> Image.Image:
    try:
        font = ImageFont.truetype("DejaVuSans.ttf", 11)
    except OSError:
        font = ImageFont.load_default()
    tiles = [pair(work, record, font, cell) for record in records]
    rows = max(1, -(-len(tiles) // columns))
    width, height = 2 * cell + 6, cell + LABEL
    out = Image.new("RGB", (columns * (width + 10), rows * (height + 10)), (120, 120, 120))
    for index, tile in enumerate(tiles):
        out.paste(tile, ((index % columns) * (width + 10) + 5, (index // columns) * (height + 10) + 5))
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("scores", type=Path)
    parser.add_argument("--work", type=Path, required=True)
    parser.add_argument("--select", default="worst", help="worst, good, symptom:NAME, or a flag combination")
    parser.add_argument("--ids", help="comma-separated ids instead of --select")
    parser.add_argument("--count", type=int, default=48)
    parser.add_argument("--seed", type=int, default=1)
    parser.add_argument("--cell", type=int, default=CELL, help="pixels per image")
    parser.add_argument("--columns", type=int, default=COLUMNS)
    parser.add_argument("--out", type=Path, required=True)
    options = parser.parse_args()
    records = report.load(options.scores)
    if options.ids:
        wanted = options.ids.split(",")
        by_id = {r["id"]: r for r in records} | {r["id"].rsplit(".", 1)[0]: r for r in records}
        chosen = [by_id[i] for i in wanted if i in by_id]
    elif options.select.startswith("symptom:"):
        wanted = options.select.split(":", 1)[1]
        pool = [r for r in records if symptoms.symptom(r) == wanted]
        chosen = sorted(random.Random(options.seed).sample(pool, min(options.count, len(pool))), key=lambda r: r["id"])
    else:
        chosen = report.select(records, options.select, options.count, options.seed)
    sheet(options.work, chosen, options.cell, options.columns).save(options.out)
    print(f"{options.out}: {len(chosen)} pairs")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

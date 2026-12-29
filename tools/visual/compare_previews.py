#!/usr/bin/env python3
"""Saved preview against our PDF page 1, for every file of a folder, in two stages.

    render: runs `cwk info`, `cwk images` and `cwk pdf` on each file (stdlib only, so it
            runs next to the cwk binary); writes WORK/<id>.preview.png, WORK/<id>.pdf and
            WORK/render.jsonl.
    score:  rasterises page 1 (pdftoppm) and scores each pair with score.py (numpy +
            Pillow; use the Docker image in this folder); writes WORK/<id>.page.png and
            the JSON lines file given by --out.

    tools/visual/compare_previews.py render --cwk target/release/cwk --work WORK DIR
    tools/visual/compare_previews.py score --work WORK --out WORK/scores.jsonl

WORK names files, so for private documents keep it outside the repository.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

TIMEOUT_SECONDS = 60
RESOLUTION_DPI = 40


def safe_id(relative: str) -> str:
    """File-system-safe id for a corpus-relative path ('a/b c.cwk' -> 'a_b_c.cwk')."""
    return re.sub(r"[^A-Za-z0-9._-]+", "_", relative).strip("_") or "file"


def run_cwk(cwk: str, *args: str) -> subprocess.CompletedProcess | None:
    try:
        return subprocess.run([cwk, *args], capture_output=True, timeout=TIMEOUT_SECONDS, check=False)
    except subprocess.TimeoutExpired:
        return None


def render_file(cwk: str, folder: Path, path: Path, work: Path) -> dict:
    relative = str(path.relative_to(folder))
    record = {"file": relative, "id": safe_id(relative), "preview": False, "pdf": False, "pages": None}
    info = run_cwk(cwk, "info", str(path))
    text = info.stdout.decode("utf-8", "replace") if info else ""
    kind = re.search(r"^kind: (\S+)", text, re.M)
    record["kind"] = kind.group(1) if kind else "-"
    record.update(structure(cwk, path))
    with tempfile.TemporaryDirectory() as scratch:
        run_cwk(cwk, "images", "--out", scratch, str(path))
        previews = sorted(Path(scratch).glob("*-preview.png"))
        if previews:
            shutil.copyfile(previews[0], work / f"{record['id']}.preview.png")
            record["preview"] = True
    if not record["preview"]:
        return record
    pdf = run_cwk(cwk, "pdf", "--out", str(work / f"{record['id']}.pdf"), str(path))
    record["pdf"] = bool(pdf and pdf.returncode == 0 and (work / f"{record['id']}.pdf").exists())
    pages = re.search(r"\((\d+) pages?", pdf.stdout.decode("utf-8", "replace")) if pdf else None
    record["pages"] = int(pages.group(1)) if pages else None
    return record


def structure(cwk: str, path: Path) -> dict:
    """Counts from `cwk json` that explain symptoms: shapes, frames, bitmaps, pictures."""
    done = run_cwk(cwk, "json", str(path))
    try:
        model = json.loads(done.stdout) if done and done.returncode == 0 else {}
    except ValueError:
        model = {}
    objects = [o for zone in model.get("zones", []) for o in zone.get("objects", []) if isinstance(o, dict)]
    return {
        "shapes": sum("Shape" in o for o in objects),
        "frames": sum("Zone" in o for o in objects),
        "bitmaps": len(model.get("bitmaps", [])),
        "pictures": max(0, len(model.get("pictures", [])) - 1),
    }


def render(options: argparse.Namespace) -> int:
    folder, work = options.folder, options.work
    work.mkdir(parents=True, exist_ok=True)
    files = sorted(p for p in folder.rglob("*") if p.is_file() and not p.name.startswith("._"))
    with ThreadPoolExecutor(options.jobs) as pool:
        records = list(pool.map(lambda path: render_file(options.cwk, folder, path, work), files))
    write_lines(work / "render.jsonl", records)
    previews = sum(r["preview"] for r in records)
    pdfs = sum(r["pdf"] for r in records)
    print(f"files: {len(records)}; with preview: {previews}; pdf ok: {pdfs}")
    return 0


def rasterise(work: Path, record: dict) -> Path | None:
    page = work / f"{record['id']}.page.png"
    stem = str(page)[: -len(".png")]
    args = ["pdftoppm", "-r", str(RESOLUTION_DPI), "-f", "1", "-l", "1", "-png", "-singlefile"]
    try:
        subprocess.run([*args, str(work / f"{record['id']}.pdf"), stem], capture_output=True, timeout=120, check=False)
    except subprocess.TimeoutExpired:
        return None
    return page if page.exists() else None


def score_record(work: Path, record: dict) -> dict:
    import score  # noqa: PLC0415
    from PIL import Image  # noqa: PLC0415 (score stage only; render stays stdlib)

    page = rasterise(work, record) if record["pdf"] else None
    if page is None:
        return {**record, "status": "no-page"}
    with Image.open(work / f"{record['id']}.preview.png") as preview, Image.open(page) as ours:
        return {**record, "status": "scored", **score.score_pair(preview, ours)}


def score_all(options: argparse.Namespace) -> int:
    work = options.work
    with (work / "render.jsonl").open(encoding="utf-8") as lines:
        records = [json.loads(line) for line in lines if line.strip()]
    records = [r for r in records if r["preview"]]
    with ThreadPoolExecutor(options.jobs) as pool:
        scored = list(pool.map(lambda record: score_record(work, record), records))
    write_lines(options.out, scored)
    print(f"pairs: {len(scored)}; scored: {sum(r['status'] == 'scored' for r in scored)}")
    return 0


def write_lines(path: Path, records: list[dict]) -> None:
    with path.open("w", encoding="utf-8") as out:
        for record in records:
            out.write(json.dumps(record, ensure_ascii=False) + "\n")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    stages = parser.add_subparsers(dest="stage", required=True)
    first = stages.add_parser("render")
    first.add_argument("folder", type=Path)
    first.add_argument("--cwk", default="target/release/cwk")
    second = stages.add_parser("score")
    second.add_argument("--out", type=Path, required=True)
    for stage in (first, second):
        stage.add_argument("--work", type=Path, required=True, help="output folder (keep outside git)")
        stage.add_argument("--jobs", type=int, default=os.cpu_count() or 4)
    options = parser.parse_args()
    return render(options) if options.stage == "render" else score_all(options)


if __name__ == "__main__":
    raise SystemExit(main())

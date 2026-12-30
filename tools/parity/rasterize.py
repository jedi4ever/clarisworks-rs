#!/usr/bin/env python3
"""Stage 2 of the writer-parity check (in the cwk-parity image, no network): page images.

Per WORK/<id>/: pdf-NNN.png (pdftoppm), html-NNN.png (Chromium: a screenshot of each
`section.page` of ours.html) and svg-NNN.png (Chromium: each svg/*-page-<n>.svg), all at
the same DPI, at most MAX_PAGES pages each. Chromium's device scale factor is DPI / 96 (a CSS
pixel is 1/96 inch, the writers' units are points), so a page of W points is W * DPI / 72
pixels wide in all three.

Usage: rasterize.py WORK [--dpi 100] [--max-pages 20] [--workers 4] [--force]
"""

import argparse
import re
import subprocess
from multiprocessing import Pool
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

Image.MAX_IMAGE_PIXELS = None  # our own screenshots of poster-sized pages

GOTO_TIMEOUT_MS = 240_000


def rasterize_pdf(folder: Path, dpi: int, max_pages: int) -> None:
    pdf = folder / "ours.pdf"
    if not pdf.exists() or list(folder.glob("pdf-*.png")):
        return
    command = ["pdftoppm", "-r", str(dpi), "-l", str(max_pages), "-png", str(pdf)]
    subprocess.run([*command, str(folder / "raw")], check=False, capture_output=True, timeout=600)
    for raw in folder.glob("raw-*.png"):
        number = int(raw.stem.rsplit("-", 1)[1])
        raw.rename(folder / f"pdf-{number:03d}.png")


def svg_number(path: Path) -> int:
    match = re.search(r"-page-(\d+)\.svg$", path.name)
    return int(match.group(1)) if match else 0


# The viewer chrome around the pages (grey body, drop shadow) is not part of a page.
PLAIN_PAGES = "body{background:#fff!important}.page{box-shadow:none!important}"


def shoot_html(page, folder: Path, max_pages: int, scale: float) -> None:
    """html-NNN.png: a screenshot of each `section.page` of ours.html, cut to the page's own
    size in device pixels (Chromium rounds an element's box outwards by a pixel)."""
    page.goto((folder / "ours.html").as_uri(), wait_until="load", timeout=GOTO_TIMEOUT_MS)
    page.add_style_tag(content=PLAIN_PAGES)
    for number, element in enumerate(page.query_selector_all("section.page")[:max_pages], 1):
        out = folder / f"html-{number:03d}.png"
        element.screenshot(path=str(out), timeout=GOTO_TIMEOUT_MS)
        box = element.bounding_box()
        if box:
            size = (max(1, round(box["width"] * scale)), max(1, round(box["height"] * scale)))
            with Image.open(out) as shot:
                if shot.size != size:
                    shot.crop((0, 0, *size)).save(out)


def rasterize_browser(browser, folder: Path, dpi: int, max_pages: int) -> None:
    context = browser.new_context(device_scale_factor=dpi / 96, viewport={"width": 1400, "height": 1000})
    page = context.new_page()
    try:
        html = folder / "ours.html"
        if html.exists() and not list(folder.glob("html-*.png")):
            shoot_html(page, folder, max_pages, dpi / 96)
        if not list(folder.glob("svg-*.png")):
            for svg in sorted((folder / "svg").glob("*.svg"), key=svg_number)[:max_pages]:
                number = svg_number(svg)
                page.goto(svg.as_uri(), wait_until="load", timeout=GOTO_TIMEOUT_MS)
                element = page.query_selector("svg")
                if element:
                    element.screenshot(path=str(folder / f"svg-{number:03d}.png"))
    except Exception as error:  # noqa: BLE001 -- one bad document must not stop the run
        (folder / "browser-error.txt").write_text(type(error).__name__ + "\n", encoding="utf-8")
    finally:
        context.close()


def work_on(job: tuple[list[str], int, int, bool]) -> int:
    folders, dpi, max_pages, force = job
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(args=["--font-render-hinting=none"])
        for name in folders:
            folder = Path(name)
            if force:
                for old in [*folder.glob("html-*.png"), *folder.glob("svg-*.png")]:
                    old.unlink()
            rasterize_pdf(folder, dpi, max_pages)
            rasterize_browser(browser, folder, dpi, max_pages)
        browser.close()
    return len(folders)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("work", type=Path)
    parser.add_argument("--dpi", type=int, default=100)
    parser.add_argument("--max-pages", type=int, default=20)
    parser.add_argument("--workers", type=int, default=4)
    parser.add_argument("--force", action="store_true", help="redo the browser pages")
    args = parser.parse_args()
    folders = sorted(str(p) for p in args.work.iterdir() if p.is_dir())
    shares = [folders[i :: args.workers] for i in range(args.workers)]
    jobs = [(share, args.dpi, args.max_pages, args.force) for share in shares if share]
    with Pool(len(jobs) or 1) as pool:
        done = sum(pool.map(work_on, jobs))
    print(f"rasterised {done} documents at {args.dpi} dpi")


if __name__ == "__main__":
    main()

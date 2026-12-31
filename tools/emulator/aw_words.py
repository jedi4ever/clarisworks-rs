"""AppleWorks's printed words of one page, from its ``page-NNN.words.tsv`` (words.py).

txtwrite lists every glyph the PostScript draws, also those a clip hides: spreadsheet text
drawn once per cell it covers, and text placed off the page. ``aw_page_words`` keeps the
words that print, each place once (compare_pages.py); ``print_area`` reads from the
PostScript whether the page was printed scaled and where its printable area ends.
"""

import re

NUMBER = r"-?\d+(?:\.\d+)?"


def print_area(postscript: str) -> tuple[bool, float] | None:
    """(scaled, bottom) of a LaserWriter 8 print; None when the PostScript lacks a page clip.

    `scaled`: the page clip (the first ``rC`` after ``%%EndPageSetup``, the printable area in
    the layout's points) is larger than the sheet (``/PageSize``) both ways, in either
    orientation: Reduce or Enlarge lays the page out on a larger paper and prints it scaled,
    and txtwrite lists the unscaled layout (public ``alice_37%``: clip 1557 x 1984 on Letter).
    `bottom`: the printable area's bottom edge from the top of the sheet
    (``%ADO_ImageableArea``, bottom-up), where the printer stops; the sheet's height when the
    area is given turned (landscape pages print turned onto portrait media).
    """
    size = re.search(rf"/PageSize \[({NUMBER}) ({NUMBER})\]", postscript)
    clip = re.search(rf"%%EndPageSetup\rgS 0 0 ({NUMBER}) ({NUMBER}) rC", postscript)
    area = re.search(rf"%ADO_ImageableArea: ({NUMBER}) ({NUMBER}) ({NUMBER}) ({NUMBER})", postscript)
    if not size or not clip:
        return None
    width, height = float(size.group(1)), float(size.group(2))
    clip_w, clip_h = float(clip.group(1)), float(clip.group(2))
    sheets = ((width, height), (height, width))
    scaled = any(clip_w > 1.02 * w and clip_h > 1.02 * h for w, h in sheets)
    bottom = height
    if area:
        left, low, right, top = (float(value) for value in area.groups())
        if (right - left > top - low) == (width > height):
            bottom = height - low
    return scaled, bottom


def aw_page_words(
    rows: list[str],
    page: tuple[float, float] | None = None,
    area: tuple[bool, float] | None = None,
    visible: list[bool] | None = None,
) -> list[str]:
    """AppleWorks's printed words of one page (``page-NNN.words.tsv`` rows), each place once.

    AppleWorks draws spilling spreadsheet text once per cell it covers, each copy clipped to
    that cell, and txtwrite lists every copy (a quarter of the public spreadsheet words); a
    word repeated at the same place (text, x0, baseline) prints once, so it counts once. A
    word wholly off the `page` (width, height in points) does not print at all (text
    continued from the previous page's columns starts left of the page); pdftotext drops
    ours there too. `area` (``print_area``) tells whether the page was printed scaled (its
    words then lie in the unscaled layout, so only left of and above it count as off) and
    where the printable area ends: a word wholly below it does not print (a drawing's chain
    overflow, which AppleWorks draws below the page edge). Without `area`, a page with a word
    far below its bottom is taken as scaled. `visible` (``ps_clips.visible_rows``, one flag per
    row) leaves out the words a clip hides inside the page (ADR 0074).
    """
    table = [row.split("\t") for row in rows]
    bottom = float("inf")
    if area is not None:
        scaled, bottom = area
    else:
        scaled = bool(page) and any(baseline(fields) > page[1] + 12 for fields in table)
    if page and scaled:
        page, bottom = (float("inf"), float("inf")), float("inf")
    seen, words = set(), []
    for index, fields in enumerate(table):
        if visible is not None and index < len(visible) and not visible[index]:
            continue
        key = tuple(fields[:3])
        if len(fields) >= 4 and page and (off_page(fields, page) or below(fields, bottom)):
            continue
        if len(fields) < 3 or key not in seen:
            seen.add(key)
            words.append(fields[0])
    return words


def baseline(fields: list[str]) -> float:
    """The baseline of a words.tsv row; 0 when it has none."""
    try:
        return float(fields[2])
    except (IndexError, ValueError):
        return 0.0


def below(fields: list[str], bottom: float) -> bool:
    """Whether a words.tsv row (text, x0, y, x1, font, size) lies wholly below `bottom`.

    The word's top is taken as its baseline less its size (txtwrite gives no ascent).
    """
    try:
        size = float(fields[5]) if len(fields) > 5 else 0.0
    except ValueError:
        size = 0.0
    return baseline(fields) - size >= bottom


def off_page(fields: list[str], page: tuple[float, float]) -> bool:
    """Whether a words.tsv row (text, x0, y, x1, ...) lies wholly outside the page."""
    try:
        x0, y, x1 = float(fields[1]), float(fields[2]), float(fields[3])
    except ValueError:
        return False
    return x1 <= 0 or x0 >= page[0] or y < 0

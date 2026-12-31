"""AppleWorks's printed words of one page, from its ``page-NNN.words.tsv`` (words.py).

txtwrite lists every glyph the PostScript draws, also those a clip hides: spreadsheet text
drawn once per cell it covers, and text placed off the page. ``aw_page_words`` keeps the
words that print, each place once (compare_pages.py).
"""


def aw_page_words(rows: list[str], page: tuple[float, float] | None = None) -> list[str]:
    """AppleWorks's printed words of one page (``page-NNN.words.tsv`` rows), each place once.

    AppleWorks draws spilling spreadsheet text once per cell it covers, each copy clipped to
    that cell, and txtwrite lists every copy (a quarter of the public spreadsheet words); a
    word repeated at the same place (text, x0, baseline) prints once, so it counts once. A
    word wholly off the `page` (width, height in points) does not print at all (text
    continued from the previous page's columns starts left of the page); pdftotext drops
    ours there too. A page with a word below its bottom was printed scaled (Reduce or
    Enlarge: txtwrite gives the unscaled layout), so only left of and above it count as off.
    """
    table = [row.split("\t") for row in rows]
    if page and any(baseline(fields) > page[1] + 12 for fields in table):
        page = (float("inf"), float("inf"))  # a scaled page: words in the unscaled layout
    seen, words = set(), []
    for fields in table:
        key = tuple(fields[:3])
        if len(fields) >= 4 and page and off_page(fields, page):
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


def off_page(fields: list[str], page: tuple[float, float]) -> bool:
    """Whether a words.tsv row (text, x0, y, x1, ...) lies wholly outside the page."""
    try:
        x0, y, x1 = float(fields[1]), float(fields[2]), float(fields[3])
    except ValueError:
        return False
    return x1 <= 0 or x0 >= page[0] or y < 0

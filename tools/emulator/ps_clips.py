"""Which of AppleWorks's printed words a clip hides, from the page's PostScript (ADR 0074).

txtwrite lists every glyph the PostScript draws, also those drawn under a clip that hides them:
a linked frame chain draws the text it cannot hold on below its last frame, line by line, under
that frame's clip (ADR 0069), so it never shows. LaserWriter 8 keeps the clip in a stack:
``gS`` / ``gR`` (also ``:imsv`` / ``:j``, ``psb`` / ``pse``, ``bu`` / ``bn``) save and restore it
and ``x y w h rC`` cuts it to a rectangle, in the layout's points from the imageable area's
top-left corner. Each text line starts with ``x y :M`` before its runs (``A``, ``J``, ``S``,
``R``, ``W``, ``V``). ``visible_rows`` gives each ``words.tsv`` row the clip of the move its
line was drawn from (drawing order on both sides) and keeps it when the middle of the word lies
inside that clip.
"""

import re

NUMBER = re.compile(r"-?(?:\d+\.?\d*|\.\d+)$")
TOKEN = re.compile(
    rb"\((?:\\.|[^()\\]|\((?:\\.|[^()\\])*\))*\)|<~.*?~>|[^\s()<>\[\]{}/%]+|/[^\s()<>\[\]{}/%]*|[\[\]{}]", re.S
)
IMAGE_DATA = re.compile(rb":(?:lm|l|k|km|x|xm|g|h|i|hm|lt|kt)\s.*?%ADOeod", re.S)
SHOWS = {b"A", b"J", b"S", b"R", b"W", b"V"}
SAVES = {b"gS": True, b"gR": False, b":imsv": True, b":j": False, b"psb": True, b"pse": False}
SAVES |= {b"bu": True, b"bn": False}
Clip = tuple[float, float, float, float] | None


def page_bodies(postscript: bytes) -> list[bytes]:
    """Each page's drawing, from ``%%EndPageSetup`` to its ``showpage``, image data removed."""
    pages = postscript.split(b"%%EndPageSetup")[1:]
    return [IMAGE_DATA.sub(b" ", page.split(b"showpage", 1)[0]) for page in pages]


def cut(clip: Clip, rect: tuple[float, float, float, float]) -> Clip:
    """`clip` cut to the rectangle x, y, w, h."""
    x0, y0, x1, y1 = rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]
    if clip is None:
        return (x0, y0, x1, y1)
    return (max(clip[0], x0), max(clip[1], y0), min(clip[2], x1), min(clip[3], y1))


def text_moves(body: bytes) -> list[tuple[float, float, Clip]]:
    """(x, y, clip) of every move a text run follows, in drawing order."""
    stack: list[Clip] = []
    clip: Clip = None
    operands: list[float] = []
    moves: list[tuple[float, float, Clip]] = []
    pending = None
    for match in TOKEN.finditer(body):
        token = match.group()
        if NUMBER.match(token.decode("latin-1")):
            operands.append(float(token))
            continue
        if token.startswith(b"(") or token.startswith(b"<"):
            continue
        if token in SAVES:
            if SAVES[token]:
                stack.append(clip)
            elif stack:
                clip = stack.pop()
        elif token == b"rC" and len(operands) >= 4:
            x, y, w, h = operands[-4:]
            clip = cut(clip, (x, y, w, h))
        elif token == b":M" and len(operands) >= 2:
            pending = (operands[-2], operands[-1], clip)
        elif token in SHOWS and pending is not None:
            moves.append(pending)
            pending = None
        operands = []
    return moves


def inside(clip: Clip, x: float, y: float) -> bool:
    """Whether the point lies in the clip (half a point of slack)."""
    return clip is None or (clip[0] - 0.5 <= x <= clip[2] + 0.5 and clip[1] - 0.5 <= y <= clip[3] + 0.5)


def fits(move: tuple[float, float, Clip], x0: float, y: float) -> bool:
    """Whether a word at x0 on baseline y can belong to the line started by `move`."""
    return abs(move[1] - y) < 0.6 and move[0] <= x0 + 1


def visible_rows(rows: list[str], body: bytes, offset: tuple[float, float]) -> list[bool] | None:
    """Per ``words.tsv`` row whether it prints; None when the rows cannot be tied to the moves.

    `offset`: the imageable area's top-left corner on the sheet (rows are in sheet points).
    """
    moves = [(x + offset[0], y + offset[1], clip) for x, y, clip in text_moves(body)]
    out, at, tied, last = [], -1, 0, None
    for row in rows:
        fields = row.split("\t")
        try:
            x0, y, x1, size = float(fields[1]), float(fields[2]), float(fields[3]), float(fields[5])
        except (IndexError, ValueError):
            out.append(True)
            continue
        if last is None or abs(y - last[1]) >= 0.5 or x0 < last[0]:
            at = next((j for j in range(at + 1, min(at + 400, len(moves))) if fits(moves[j], x0, y)), at)
        while at + 1 < len(moves) and abs(moves[at + 1][1] - y) < 0.6 and moves[at][0] < moves[at + 1][0] <= x0 + 1:
            at += 1
        matched = at >= 0 and abs(moves[at][1] - y) < 0.6
        tied += matched
        out.append(not matched or inside(moves[at][2], (x0 + x1) / 2 - offset[0], y - 0.35 * size - offset[1]))
        last = (x0, y)
    return out if rows and tied >= 0.5 * len(rows) else None


def page_offset(postscript: str) -> tuple[float, float] | None:
    """The imageable area's top-left corner on the sheet (sheet points, y down); None if unknown."""
    size = re.search(r"/PageSize \[(\d+(?:\.\d+)?) (\d+(?:\.\d+)?)\]", postscript)
    area = re.search(r"%ADO_ImageableArea: (\S+) (\S+) (\S+) (\S+)", postscript)
    if not size or not area:
        return None
    left, _low, _right, top = (float(v) for v in area.groups())
    return left, float(size.group(2)) - top

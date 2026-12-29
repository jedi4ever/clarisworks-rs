"""HTML building blocks: escaping, links, the page frame, CSV as a table, failed runs."""

import csv
import html
import io
import itertools
from urllib.parse import urlencode

STYLE = """
body { font: 14px/1.4 system-ui, sans-serif; margin: 0 auto; max-width: 1200px; padding: 1em; color: #222; }
a { color: #0645ad; text-decoration: none; } a:hover { text-decoration: underline; }
header { display: flex; gap: 1em; align-items: center; flex-wrap: wrap; border-bottom: 1px solid #ccc; }
header h1 { font-size: 1.2em; margin: .4em 0; word-break: break-all; }
nav.tabs a, nav.steps a { padding: .3em .7em; border: 1px solid #ccc; border-radius: 4px; margin-right: .3em; }
nav.tabs a.current { background: #222; color: #fff; }
nav.tabs, nav.steps { margin: .8em 0; }
pre { background: #f6f6f6; padding: .8em; overflow: auto; white-space: pre-wrap; word-break: break-word; }
pre.error { background: #fdecea; border-left: 4px solid #c62828; }
ul.tree { list-style: none; padding-left: 1.2em; } details > summary { cursor: pointer; font-weight: 600; }
.meta { color: #777; font-size: .9em; margin-left: .5em; }
table.csv { border-collapse: collapse; margin-bottom: 1.5em; }
table.csv td { border: 1px solid #ddd; padding: 2px 6px; }
.grid { display: flex; flex-wrap: wrap; gap: 1em; }
.grid figure { margin: 0; padding: .5em; border: 1px solid #ddd; max-width: 360px; }
.grid img { max-width: 340px; max-height: 340px; image-rendering: pixelated; background: #fff; }
figcaption { font-size: .85em; color: #555; word-break: break-all; }
iframe.pdf { width: 100%; height: 80vh; border: 1px solid #ccc; }
form.search input[type=search] { width: 24em; padding: .3em; }
"""


def esc(text: object) -> str:
    """Text escaped for HTML content and quoted attributes."""
    return html.escape(str(text), quote=True)


def href(path: str, **params: str | None) -> str:
    """An escaped URL for an attribute; empty parameters are left out."""
    query = urlencode({name: value for name, value in params.items() if value})
    return esc(f"{path}?{query}" if query else path)


def page(title: str, body: str) -> bytes:
    """A complete HTML page."""
    return (
        '<!doctype html><html lang="en"><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width, initial-scale=1">'
        f'<title>{esc(title)} - cwk viewer</title><link rel="stylesheet" href="/style.css">'
        f"</head><body>{body}</body></html>"
    ).encode()


def preformatted(data: bytes, limit: int = 2_000_000) -> str:
    """Command output as a <pre> block, cut at `limit` bytes."""
    text = data[:limit].decode("utf-8", errors="replace")
    note = f'<p class="meta">Cut at {limit} of {len(data)} bytes.</p>' if len(data) > limit else ""
    return f"<pre>{esc(text)}</pre>{note}"


def csv_table(text: str, max_rows: int = 1000) -> str:
    """A CSV document as an HTML table, at most `max_rows` rows."""
    try:
        rows = list(itertools.islice(csv.reader(io.StringIO(text)), max_rows + 1))
    except csv.Error as error:
        return f'<p class="meta">Not readable as CSV ({esc(error)}).</p><pre>{esc(text[:100_000])}</pre>'
    body = "".join("<tr>" + "".join(f"<td>{esc(cell)}</td>" for cell in row) + "</tr>" for row in rows[:max_rows])
    note = f'<p class="meta">First {max_rows} rows shown.</p>' if len(rows) > max_rows else ""
    return f'<table class="csv">{body}</table>{note}'


def failure(label: str, code: int, stderr: str) -> str:
    """A failed (or noisy) cwk run: exit code and stderr."""
    return f'<pre class="error">{esc(label)}: exit code {code}\n{esc(stderr)}</pre>'

"""The file page: one document's converted outputs, one tab per cwk command."""

from dataclasses import dataclass

from viewer_converter import ENCODINGS, PDF_NAME, RunResult
from viewer_html import csv_table, esc, failure, href, page, preformatted

TABS = ("info", "text", "tables", "pictures", "pdf")
PICTURE_SUFFIXES = (".png",)


@dataclass(frozen=True)
class FileView:
    """What the file page shows: the document, the tab, its cwk result and the neighbours."""

    path: str
    tab: str
    query: str
    encoding: str
    previous: str | None
    following: str | None
    result: RunResult


def step_for(tab: str, encoding: str) -> str:
    """The converter step behind a tab."""
    return {"text": f"text-{encoding}", "pictures": "images"}.get(tab, tab)


def read_text(result: RunResult, name: str) -> str:
    assert result.out_dir is not None
    return (result.out_dir / name).read_bytes().decode("utf-8", errors="replace")


def text_tab(view: FileView) -> str:
    options = "".join(
        f'<option value="{name}"{" selected" if name == view.encoding else ""}>{name}</option>' for name in ENCODINGS
    )
    form = (
        '<form method="get" action="/file">'
        f'<input type="hidden" name="p" value="{esc(view.path)}"><input type="hidden" name="tab" value="text">'
        f'<input type="hidden" name="q" value="{esc(view.query)}">'
        f'Encoding <select name="enc">{options}</select> <button type="submit">Show</button></form>'
    )
    return form + preformatted(view.result.stdout)


def asset_link(view: FileView, step: str, name: str) -> str:
    return href("/asset", p=view.path, step=step, name=name)


def tables_tab(view: FileView) -> str:
    names = [name for name in view.result.files() if name.lower().endswith(".csv")]
    if not names:
        return "<p>No tables.</p>"
    parts = []
    for name in names:
        link = f'<a href="{asset_link(view, "tables", name)}">download CSV</a>'
        parts.append(f"<h3>{esc(name)} <small>{link}</small></h3>{csv_table(read_text(view.result, name))}")
    return "".join(parts)


def pictures_tab(view: FileView) -> str:
    names = view.result.files()
    if not names:
        return "<p>No pictures.</p>"
    figures, others = [], []
    for name in names:
        link = asset_link(view, "images", name)
        if name.lower().endswith(PICTURE_SUFFIXES):
            figures.append(
                f'<figure><a href="{link}"><img src="{link}" alt="{esc(name)}" loading="lazy"></a>'
                f"<figcaption>{esc(name)}</figcaption></figure>"
            )
        else:
            others.append(f'<li><a href="{link}">{esc(name)}</a> (download)</li>')
    other_list = f"<h3>Other files</h3><ul>{''.join(others)}</ul>" if others else ""
    return f'<div class="grid">{"".join(figures)}</div>{other_list}'


def pdf_tab(view: FileView) -> str:
    if PDF_NAME not in view.result.files():
        return "<p>No PDF was written.</p>"
    inline = href("/pdf", p=view.path)
    download = href("/pdf", p=view.path, download="1")
    return (
        f'<p><a href="{inline}">open PDF</a> · <a href="{download}">download PDF</a></p>'
        f'<iframe class="pdf" src="{inline}" title="PDF"></iframe>'
    )


def tab_body(view: FileView) -> str:
    if view.tab == "text":
        return text_tab(view)
    if view.tab == "tables":
        return tables_tab(view)
    if view.tab == "pictures":
        return pictures_tab(view)
    if view.tab == "pdf":
        return pdf_tab(view)
    return preformatted(view.result.stdout)


def navigation(view: FileView) -> str:
    def link(target: str | None, label: str) -> str:
        if target is None:
            return f'<span class="meta">{label}</span>'
        return f'<a href="{href("/file", p=target, tab=view.tab, q=view.query)}" title="{esc(target)}">{label}</a>'

    back = f'<a href="{href("/", q=view.query)}">index</a>'
    json_link = f'<a href="{href("/json", p=view.path)}">JSON</a>'
    steps = f"{link(view.previous, '← previous')} {link(view.following, 'next →')}"
    return f'<nav class="steps">{back} {steps} {json_link}</nav>'


def file_page(view: FileView) -> bytes:
    tabs = "".join(
        f'<a class="{"current" if name == view.tab else ""}" '
        f'href="{href("/file", p=view.path, tab=name, q=view.query)}">{name}</a>'
        for name in TABS
    )
    result = view.result
    problem = ""
    if not result.ok or result.stderr.strip():
        problem = failure(f"cwk {step_for(view.tab, view.encoding)}", result.code, result.stderr)
    header = f"<header><h1>{esc(view.path)}</h1></header>{navigation(view)}"
    return page(view.path, f'{header}<nav class="tabs">{tabs}</nav>{problem}{tab_body(view)}')

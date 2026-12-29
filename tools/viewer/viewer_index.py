"""The index page: a search box and a folder tree of the documents under the root."""

from viewer_html import esc, href, page


def summary_label(info_stdout: bytes) -> str:
    """`generation · kind` from the output of `cwk info`, or '' if neither is there."""
    fields = {}
    for line in info_stdout.decode("utf-8", errors="replace").splitlines():
        name, _, value = line.partition(": ")
        if name in ("generation", "kind"):
            fields[name] = value.split(" (")[0].strip()
    return " · ".join(fields[name] for name in ("generation", "kind") if name in fields)


def build_tree(documents: list[str]) -> dict:
    """Nested folders: {'files': [path, ...], 'folders': {name: subtree}}."""
    root: dict = {"files": [], "folders": {}}
    for path in documents:
        node = root
        for folder in path.split("/")[:-1]:
            node = node["folders"].setdefault(folder, {"files": [], "folders": {}})
        node["files"].append(path)
    return root


def count_files(node: dict) -> int:
    return len(node["files"]) + sum(count_files(child) for child in node["folders"].values())


def render_tree(node: dict, query: str, summaries: dict[str, str], open_all: bool) -> str:
    items = []
    for name in sorted(node["folders"], key=str.lower):
        child = node["folders"][name]
        opened = " open" if open_all else ""
        inner = render_tree(child, query, summaries, open_all)
        items.append(
            f"<li><details{opened}><summary>{esc(name)}/"
            f'<span class="meta">{count_files(child)} files</span></summary>{inner}</details></li>'
        )
    for path in node["files"]:
        label = summaries.get(path, "")
        meta = f'<span class="meta">{esc(label)}</span>' if label else ""
        name = path.rsplit("/", 1)[-1]
        items.append(f'<li><a href="{href("/file", p=path, q=query)}">{esc(name)}</a>{meta}</li>')
    return f'<ul class="tree">{"".join(items)}</ul>'


def index_page(documents: list[str], total: int, query: str, summaries: dict[str, str]) -> bytes:
    """The index: `documents` (already filtered by `query`) out of `total` under the root."""
    search = (
        '<form class="search" method="get" action="/">'
        f'<input type="search" name="q" value="{esc(query)}" placeholder="Search file names" autofocus> '
        '<button type="submit">Search</button></form>'
    )
    shown = f"{len(documents)} of {total} documents" if query else f"{total} documents"
    known = sum(1 for path in documents if path in summaries)
    counts = f'<p class="meta">{shown}; {known} already converted (kind shown).</p>'
    tree = build_tree(documents)
    body = render_tree(tree, query, summaries, open_all=bool(query) or total <= 50)
    if not documents:
        body = "<p>No documents.</p>"
    return page("Documents", f"<header><h1>cwk viewer</h1>{search}</header>{counts}{body}")

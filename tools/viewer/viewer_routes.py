"""HTTP routes of the viewer: GET only, every path checked against the root, strict headers."""

import contextlib
import re
import sys
from dataclasses import dataclass
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, quote, urlsplit

from viewer_converter import ENCODINGS, PDF_NAME, Converter
from viewer_file_page import TABS, FileView, file_page, step_for
from viewer_html import STYLE
from viewer_index import index_page, summary_label
from viewer_paths import is_document_name, list_documents, matches, neighbours, resolve_inside

HTML_POLICY = (
    "default-src 'none'; style-src 'self'; img-src 'self'; frame-src 'self'; "
    "form-action 'self'; base-uri 'none'; frame-ancestors 'self'"
)
ASSET_TYPES = {
    ".png": ("image/png", False),
    ".csv": ("text/csv; charset=utf-8", True),
    ".eps": ("application/postscript", True),
    ".pct": ("application/octet-stream", True),
}


@dataclass(frozen=True)
class ViewerConfig:
    root: Path
    converter: Converter
    log_requests: bool = True


class ViewerServer(ThreadingHTTPServer):
    """A threading HTTP server that carries the viewer's configuration."""

    daemon_threads = True

    def __init__(self, address: tuple[str, int], config: ViewerConfig):
        super().__init__(address, ViewerHandler)
        self.viewer_config = config


class ViewerHandler(BaseHTTPRequestHandler):
    """Serves the index, file pages and the files cwk wrote; nothing else."""

    server_version = "cwk-viewer"
    sys_version = ""

    @property
    def config(self) -> ViewerConfig:
        assert isinstance(self.server, ViewerServer)
        return self.server.viewer_config

    def do_GET(self) -> None:  # noqa: N802 (name fixed by http.server)
        url = urlsplit(self.path)
        params = {name: values[0] for name, values in parse_qs(url.query).items()}
        route = ROUTES.get(url.path)
        if route is None:
            self.send_error(404)
            return
        with contextlib.suppress(BrokenPipeError, ConnectionResetError):
            route(self, params)

    def log_message(self, format: str, *args: object) -> None:  # noqa: A002 (signature of http.server)
        # The query holds private file names; log the route only.
        if not self.config.log_requests:
            return
        line = re.sub(r"\?\S*", "", format % args)
        sys.stderr.write(f"{self.address_string()} {line}\n")

    def send_body(self, status: int, content_type: str, body: bytes, extra: dict[str, str] | None = None) -> None:
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("X-Frame-Options", "SAMEORIGIN")
        self.send_header("Referrer-Policy", "no-referrer")
        self.send_header("Cache-Control", "no-store")
        policy = HTML_POLICY if content_type.startswith(("text/html", "text/css")) else "frame-ancestors 'self'"
        self.send_header("Content-Security-Policy", policy)
        for name, value in (extra or {}).items():
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(body)

    def send_text(self, status: int, text: str) -> None:
        self.send_body(status, "text/plain; charset=utf-8", text.encode())

    def document(self, params: dict[str, str]) -> Path | None:
        relative = params.get("p", "")
        path = resolve_inside(self.config.root, relative) if is_document_name(relative.rsplit("/", 1)[-1]) else None
        if path is None:
            self.send_error(404)
        return path


def attachment(name: str, download: bool) -> dict[str, str]:
    kind = "attachment" if download else "inline"
    return {"Content-Disposition": f"{kind}; filename*=UTF-8''{quote(name)}"}


def index_route(handler: ViewerHandler, params: dict[str, str]) -> None:
    root, converter = handler.config.root, handler.config.converter
    everything = list_documents(root)
    query = params.get("q", "").strip()
    shown = [path for path in everything if matches(path, query)]
    summaries = {}
    for path in shown:
        cached = converter.cached(root / path, "info")
        if cached is not None and (label := summary_label(cached.stdout)):
            summaries[path] = label
    handler.send_body(200, "text/html; charset=utf-8", index_page(shown, len(everything), query, summaries))


def file_route(handler: ViewerHandler, params: dict[str, str]) -> None:
    if (document := handler.document(params)) is None:
        return
    tab = params.get("tab", "info")
    tab = tab if tab in TABS else "info"
    encoding = params.get("enc", "auto")
    encoding = encoding if encoding in ENCODINGS else "auto"
    query = params.get("q", "").strip()
    documents = [path for path in list_documents(handler.config.root) if matches(path, query)]
    previous, following = neighbours(documents, params["p"])
    result = handler.config.converter.run(document, step_for(tab, encoding))
    view = FileView(params["p"], tab, query, encoding, previous, following, result)
    handler.send_body(200, "text/html; charset=utf-8", file_page(view))


def pdf_route(handler: ViewerHandler, params: dict[str, str]) -> None:
    if (document := handler.document(params)) is None:
        return
    result = handler.config.converter.run(document, "pdf")
    if PDF_NAME not in result.files() or result.out_dir is None:
        handler.send_text(500, f"cwk pdf: exit code {result.code}\n{result.stderr}")
        return
    body = (result.out_dir / PDF_NAME).read_bytes()
    headers = attachment(f"{document.stem}.pdf", params.get("download") == "1")
    handler.send_body(200, "application/pdf", body, headers)


def json_route(handler: ViewerHandler, params: dict[str, str]) -> None:
    if (document := handler.document(params)) is None:
        return
    result = handler.config.converter.run(document, "json")
    if not result.ok:
        handler.send_text(500, f"cwk json: exit code {result.code}\n{result.stderr}")
        return
    handler.send_body(200, "application/json; charset=utf-8", result.stdout)


def asset_route(handler: ViewerHandler, params: dict[str, str]) -> None:
    step, name = params.get("step", ""), params.get("name", "")
    kind = ASSET_TYPES.get(Path(name).suffix.lower())
    if step not in ("images", "tables") or kind is None or "/" in name or name.startswith("."):
        handler.send_error(404)
        return
    if (document := handler.document(params)) is None:
        return
    result = handler.config.converter.run(document, step)
    if name not in result.files() or result.out_dir is None:
        handler.send_error(404)
        return
    content_type, download = kind
    handler.send_body(200, content_type, (result.out_dir / name).read_bytes(), attachment(name, download))


def style_route(handler: ViewerHandler, _params: dict[str, str]) -> None:
    handler.send_body(200, "text/css; charset=utf-8", STYLE.encode())


ROUTES = {
    "/": index_route,
    "/file": file_route,
    "/pdf": pdf_route,
    "/json": json_route,
    "/asset": asset_route,
    "/style.css": style_route,
}

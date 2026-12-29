#!/usr/bin/env python3
"""cwk viewer: browse a folder of ClarisWorks documents and their cwk outputs in a browser.

Python 3 standard library only. Example:

    tools/viewer/cwk_viewer.py --root ~/documents --cwk target/release/cwk --host 127.0.0.1 --port 8640
"""

import argparse
import os
import sys
from pathlib import Path

from viewer_converter import Converter
from viewer_routes import ViewerConfig, ViewerServer

ANY_HOST = ("", "0.0.0.0", "::", "[::]")


def parse_arguments(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    env = os.environ.get
    parser.add_argument("--root", default=env("CWK_VIEWER_ROOT"), help="folder of documents to serve")
    parser.add_argument("--cwk", default=env("CWK_VIEWER_CWK", "cwk"), help="path of the cwk binary")
    parser.add_argument("--host", default=env("CWK_VIEWER_HOST", "127.0.0.1"), help="address to bind")
    parser.add_argument("--port", type=int, default=int(env("CWK_VIEWER_PORT", "8640")))
    default_cache = Path(env("XDG_CACHE_HOME", str(Path.home() / ".cache"))) / "cwk-viewer"
    parser.add_argument("--cache", default=env("CWK_VIEWER_CACHE", str(default_cache)), help="cache folder")
    parser.add_argument("--timeout", type=float, default=60.0, help="seconds per cwk run")
    parser.add_argument("--workers", type=int, default=4, help="cwk runs at once")
    parser.add_argument("--allow-any-host", action="store_true", help="allow binding every interface")
    return parser.parse_args(argv)


def check_arguments(arguments: argparse.Namespace) -> str | None:
    """Why the arguments cannot be used, or None."""
    if not arguments.root or not Path(arguments.root).expanduser().is_dir():
        return "--root must be an existing folder"
    if arguments.host in ANY_HOST and not arguments.allow_any_host:
        return f"refusing to bind {arguments.host or 'every interface'!r} without --allow-any-host"
    cwk = Path(arguments.cwk).expanduser()
    if not cwk.is_file() or not os.access(cwk, os.X_OK):
        return f"--cwk {arguments.cwk!r} is not an executable file"
    return None


def make_server(arguments: argparse.Namespace) -> ViewerServer:
    cache = Path(arguments.cache).expanduser()
    cache.mkdir(mode=0o700, parents=True, exist_ok=True)
    cache.chmod(0o700)
    cwk = Path(arguments.cwk).expanduser().resolve()
    converter = Converter(cwk, cache, timeout=arguments.timeout, workers=arguments.workers)
    root = Path(arguments.root).expanduser().resolve()
    config = ViewerConfig(root, converter, log_requests=getattr(arguments, "log_requests", True))
    return ViewerServer((arguments.host, arguments.port), config)


def main(argv: list[str]) -> int:
    arguments = parse_arguments(argv)
    if problem := check_arguments(arguments):
        print(f"cwk-viewer: {problem}", file=sys.stderr)
        return 2
    server = make_server(arguments)
    host, port = server.server_address[:2]
    print(f"cwk-viewer: serving on http://{host}:{port}/", file=sys.stderr, flush=True)
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        pass
    finally:
        server.server_close()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

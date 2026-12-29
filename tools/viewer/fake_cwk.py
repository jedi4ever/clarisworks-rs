"""A stand-in cwk for the viewer tests: answers each command from the document's name."""

import os
import sys
import tempfile
from pathlib import Path

SCRIPT = r"""
import pathlib, sys, time
args = sys.argv[1:]
with open(pathlib.Path(__file__).with_name("calls.log"), "a") as log:
    log.write(" ".join(args[:1]) + "\n")
document = pathlib.Path(args[-1])
if "broken" in document.name:
    sys.stderr.write("cwk: not a ClarisWorks document\n")
    sys.exit(2)
if "slow" in document.name:
    time.sleep(5)
command = args[0]
if command == "info":
    print("generation: AppleWorks6 (byte 6)\nkind: WordProcessing\ntext frames: 1")
elif command == "text":
    print("encoding " + args[2] + ": <script>alert(1)</script> & done")
elif command == "json":
    print('{"kind": "WordProcessing"}')
elif command == "table":
    out = pathlib.Path(args[2])
    (out / "sheet-1.csv").write_text('a,"<b>",c\n1,2,3\n')
elif command == "images":
    out = pathlib.Path(args[2])
    (out / "doc-preview.png").write_bytes(b"\x89PNG\r\n\x1a\nfake")
    (out / "doc-eps-1.eps").write_text("%!PS-Adobe-3.0 EPSF-3.0\n")
    sys.stderr.write("warning: one picture kept as PICT\n")
elif command == "pdf":
    pathlib.Path(args[2]).write_bytes(b"%PDF-1.4\n%%EOF\n")
"""


def make_fake_cwk(folder: Path) -> Path:
    """Writes the fake cwk into `folder` and returns its path; calls are logged to calls.log."""
    path = folder / "cwk"
    path.write_text(f"#!{sys.executable}\n{SCRIPT}")
    path.chmod(0o755)
    return path


def calls(fake_cwk: Path) -> list[str]:
    log = fake_cwk.with_name("calls.log")
    return log.read_text().split() if log.exists() else []


def make_tree() -> tuple[tempfile.TemporaryDirectory, Path, Path, Path]:
    """A temporary folder with `root/` documents, a fake cwk and a cache: (handle, root, cwk, cache)."""
    handle = tempfile.TemporaryDirectory()
    base = Path(handle.name)
    root = base / "root"
    (root / "letters" / "1999").mkdir(parents=True)
    (root / "letters" / "Brief <één>.cwk").write_bytes(b"x")
    (root / "letters" / "1999" / "broken.cwk").write_bytes(b"x")
    (root / "Alpha.cwk").write_bytes(b"x")
    (root / "notes.txt").write_text("not a document")
    (root / ".hidden.cwk").write_bytes(b"x")
    (base / "secret.cwk").write_bytes(b"outside")
    os.symlink(base / "secret.cwk", root / "escape.cwk")
    tools = base / "tools"
    tools.mkdir()
    return handle, root.resolve(), make_fake_cwk(tools), base / "cache"

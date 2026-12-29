"""Runs cwk on demand, a few at a time, and caches each result per document version and cwk build."""

import hashlib
import os
import shutil
import subprocess
import threading
import uuid
from dataclasses import dataclass
from pathlib import Path

ENCODINGS = ("auto", "mac-roman", "windows-1252", "shift-jis")
STEPS = ("info", "json", "tables", "images", "pdf", *(f"text-{name}" for name in ENCODINGS))
PDF_NAME = "document.pdf"


@dataclass(frozen=True)
class RunResult:
    """One cwk run: exit code, output and the directory holding the files it wrote."""

    code: int
    stdout: bytes
    stderr: str
    out_dir: Path | None

    @property
    def ok(self) -> bool:
        return self.code == 0

    def files(self) -> list[str]:
        if self.out_dir is None or not self.out_dir.is_dir():
            return []
        return sorted(name for name in os.listdir(self.out_dir) if (self.out_dir / name).is_file())


def step_arguments(step: str, document: Path, out_dir: Path) -> list[str]:
    """The cwk arguments for one conversion step."""
    if step.startswith("text-"):
        return ["text", "--encoding", step.removeprefix("text-"), str(document)]
    if step == "tables":
        return ["table", "--out", str(out_dir), str(document)]
    if step == "images":
        return ["images", "--out", str(out_dir), str(document)]
    if step == "pdf":
        return ["pdf", "--out", str(out_dir / PDF_NAME), str(document)]
    return [step, str(document)]


def load_result(step_dir: Path) -> RunResult:
    return RunResult(
        code=int((step_dir / "code").read_text()),
        stdout=(step_dir / "stdout").read_bytes(),
        stderr=(step_dir / "stderr").read_text(errors="replace"),
        out_dir=step_dir / "out",
    )


class Converter:
    """Runs `cwk` with a timeout and at most `workers` processes at once."""

    def __init__(self, cwk: Path, cache: Path, timeout: float = 60.0, workers: int = 4):
        self.cwk = Path(cwk)
        self.cache = Path(cache)
        self.timeout = timeout
        self._slots = threading.BoundedSemaphore(workers)
        self._locks: dict[Path, threading.Lock] = {}
        self._locks_guard = threading.Lock()

    def document_dir(self, document: Path) -> Path:
        """Cache directory for this version of `document` and this build of cwk."""
        doc, tool = document.stat(), self.cwk.stat()
        key = f"{document}\0{doc.st_mtime_ns}\0{doc.st_size}\0{tool.st_mtime_ns}\0{tool.st_size}"
        return self.cache / hashlib.sha256(key.encode("utf-8", "surrogateescape")).hexdigest()[:32]

    def cached(self, document: Path, step: str) -> RunResult | None:
        """The stored result of `step`, without running anything."""
        try:
            step_dir = self.document_dir(document) / step
        except OSError:
            return None
        return load_result(step_dir) if (step_dir / "code").is_file() else None

    def run(self, document: Path, step: str) -> RunResult:
        """The result of `step`, from the cache or by running cwk now."""
        if step not in STEPS:
            raise ValueError(f"unknown step {step!r}")
        target = self.document_dir(document) / step
        with self._lock_for(target):
            if (target / "code").is_file():
                return load_result(target)
            with self._slots:
                return self._convert(document, step, target)

    def _lock_for(self, target: Path) -> threading.Lock:
        with self._locks_guard:
            return self._locks.setdefault(target, threading.Lock())

    def _convert(self, document: Path, step: str, target: Path) -> RunResult:
        target.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
        work = target.parent / f".tmp-{step}-{uuid.uuid4().hex}"
        out = work / "out"
        out.mkdir(mode=0o700, parents=True)
        command = [str(self.cwk), *step_arguments(step, document, out)]
        try:
            process = subprocess.run(
                command, capture_output=True, timeout=self.timeout, check=False, stdin=subprocess.DEVNULL
            )
        except subprocess.TimeoutExpired:
            shutil.rmtree(work, ignore_errors=True)
            return RunResult(-1, b"", f"cwk timed out after {self.timeout:g} s (not cached)", None)
        except OSError as error:
            shutil.rmtree(work, ignore_errors=True)
            return RunResult(-1, b"", f"could not run cwk: {error}", None)
        (work / "stdout").write_bytes(process.stdout)
        (work / "stderr").write_bytes(process.stderr)
        (work / "code").write_text(str(process.returncode))
        work.rename(target)
        return load_result(target)

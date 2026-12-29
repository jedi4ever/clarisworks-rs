"""Maps request paths to documents under the served root and never outside it."""

import os
from pathlib import Path

DOCUMENT_SUFFIXES = (".cwk", ".cws", ".cwd")


def resolve_inside(root: Path, relative: str) -> Path | None:
    """The real path of `relative` under `root`, or None if it is not a regular file inside it.

    `root` must already be resolved. `..`, empty and `.` segments, absolute paths, NUL bytes and
    symlinks that lead outside the root are refused.
    """
    if not relative or "\x00" in relative or "\\" in relative:
        return None
    if any(part in ("", ".", "..") for part in relative.split("/")):
        return None
    candidate = (root / relative).resolve()
    if not candidate.is_relative_to(root) or not candidate.is_file():
        return None
    return candidate


def is_document_name(name: str) -> bool:
    return not name.startswith(".") and name.lower().endswith(DOCUMENT_SUFFIXES)


def list_documents(root: Path) -> list[str]:
    """Relative paths (with `/`) of every document under `root`, sorted case-insensitively."""
    found = []
    for directory, subdirectories, names in os.walk(root, followlinks=False):
        subdirectories[:] = [name for name in subdirectories if not name.startswith(".")]
        base = Path(directory)
        for name in names:
            if not is_document_name(name):
                continue
            relative = (base / name).relative_to(root).as_posix()
            if resolve_inside(root, relative) is not None:
                found.append(relative)
    return sorted(found, key=lambda path: (path.lower(), path))


def matches(relative: str, query: str) -> bool:
    """Every whitespace-separated word of `query` occurs in the path (case-insensitive)."""
    lowered = relative.lower()
    return all(word in lowered for word in query.lower().split())


def neighbours(documents: list[str], current: str) -> tuple[str | None, str | None]:
    """The documents before and after `current` in `documents`."""
    if current not in documents:
        return None, None
    index = documents.index(current)
    previous = documents[index - 1] if index > 0 else None
    following = documents[index + 1] if index + 1 < len(documents) else None
    return previous, following

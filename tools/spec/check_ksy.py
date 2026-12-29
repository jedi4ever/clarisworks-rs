#!/usr/bin/env python3
"""Check docs/format/clarisworks.ksy against the corpus and against our parser.

Compiles the Kaitai spec to Python, then for every corpus file compares what the spec reads
(header, end table, SNAP preview, text DSET zones) with `cwk json`. Exit code 1 on any
disagreement. Needs the Kaitai Struct compiler (`KSC`, default `kaitai-struct-compiler` on
PATH; it needs Java) and the `kaitaistruct` Python runtime (MIT): `make ksy-check`.
"""

import importlib.util
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

from kaitaistruct import KaitaiStream  # ty: ignore[unresolved-import] - provided by uv --with

SPEC = Path("docs/format/clarisworks.ksy")
CWK = Path("target/release/cwk")
KIND_NAMES = {
    "drawing": "Drawing",
    "word_processing": "WordProcessing",
    "spreadsheet": "Spreadsheet",
    "database": "Database",
    "painting": "Painting",
    "presentation": "Presentation",
}


def load_spec(ksc: str, out_dir: Path):
    subprocess.run([ksc, "-t", "python", "--outdir", str(out_dir), str(SPEC)], check=True)
    spec = importlib.util.spec_from_file_location("clarisworks", out_dir / "clarisworks.py")
    if spec is None or spec.loader is None:
        raise RuntimeError("the Kaitai compiler wrote no clarisworks.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def text_zone_at(module, data: bytes, offset: int) -> bytes | None:
    """The zone's text if the spec reads it and the checks Kaitai cannot express hold."""
    stream = KaitaiStream(io.BytesIO(data))
    stream.seek(offset)
    try:
        zone = module.Clarisworks.TextZone(stream)
    except Exception:  # noqa: BLE001 - any spec failure means "not a text zone"
        return None
    expected = 0
    for descriptor in zone.descriptors:
        if descriptor.logical_offset != expected:
            return None
        expected += descriptor.len_text
    text = b"".join(chunk.text for chunk in zone.chunks)
    if len(text) != zone.num_chars + 1 or not text.endswith(b"\0"):
        return None
    return text[:-1]


def dset_offsets(data: bytes) -> list[int]:
    offsets, at = [], data.find(b"DSET")
    while at >= 0:
        offsets.append(at)
        at = data.find(b"DSET", at + 1)
    return offsets


def check_file(module, path: Path, counts: Counter) -> list[str]:
    data = path.read_bytes()
    if data[4:8] != b"BOBO":
        return []
    ours = json.loads(subprocess.run([str(CWK), "json", str(path)], check=True, capture_output=True).stdout)
    doc = module.Clarisworks.from_bytes(data)
    problems = []
    kind = KIND_NAMES.get(getattr(doc.kind, "name", ""), str(doc.kind))
    if (doc.generation, kind) != (ours["header"]["generation_byte"], ours["header"]["kind"]):
        problems.append(f"header {doc.generation}/{kind} vs {ours['header']}")
    counts["header"] += 1
    if doc.has_end_table:
        problems += check_end_table(doc.end_table, ours, counts)
    spec_frames = {o: t for o in dset_offsets(data) if (t := text_zone_at(module, data, o)) is not None}
    our_frames = {f["offset"]: bytes(f["text"]) for f in ours["text_frames"]}
    for offset, text in our_frames.items():
        if spec_frames.get(offset) != text:
            problems.append(f"text zone at {offset}: the spec does not read our text")
    # Zones the spec reads but our parser rejects: today their character-run block fails our
    # run-order check and the whole frame is dropped (see docs/learnings/other-repos.md).
    for offset in sorted(set(spec_frames) - set(our_frames)):
        print(f"note: {path.name}: text zone at {offset} read by the spec only")
        counts["spec_only_zones"] += 1
    counts["text_zones"] += len(our_frames)
    return problems


def check_end_table(table, ours: dict, counts: Counter) -> list[str]:
    problems = [f"ETBL entry {e.tag} points at {e.zone_tag}" for e in table.entries if e.zone_tag != e.tag]
    counts["end_tables"] += 1
    counts["end_table_entries"] += len(table.entries)
    previews = [p for p in ours["pictures"] if p["kind"] == "Preview"]
    snaps = [e for e in table.entries if e.tag == "SNAP"]
    for entry in snaps:
        start = entry.ofs_zone + 13
        if not any(p["offset"] in (start, start - 4) for p in previews):
            problems.append(f"SNAP at {entry.ofs_zone} not among our previews")
        counts["snap_previews"] += 1
    return problems


def main() -> int:
    corpus = Path(sys.argv[1] if len(sys.argv) > 1 else "corpus") / "files"
    ksc = shutil.which(os.environ.get("KSC", "kaitai-struct-compiler"))
    if ksc is None or not CWK.exists() or not corpus.is_dir():
        print("needs KSC (Kaitai compiler), target/release/cwk and the corpus", file=sys.stderr)
        return 1
    counts: Counter = Counter()
    failures = 0
    with tempfile.TemporaryDirectory() as out_dir:
        module = load_spec(ksc, Path(out_dir))
        for path in sorted(p for p in corpus.rglob("*") if p.is_file()):
            for problem in check_file(module, path, counts):
                failures += 1
                print(f"{path.relative_to(corpus)}: {problem}")
    print(", ".join(f"{key}={value}" for key, value in sorted(counts.items())), f"failures={failures}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())

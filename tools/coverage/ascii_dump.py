"""Reads libmwaw's annotated debug dumps (`main-1.ascii`).

A full-debug libmwaw build writes one line per decoded structure:

    000836 [Entries(GroupDef):normal,id=1,f1=188,]445345540000011c|0004...
    Skip : 000d1a-15df9

Offset, an optional bracketed note, then the bytes as hex (`|` marks
where libmwaw stopped decoding). Lines without a note are bytes libmwaw
did not explain; `Skip` ranges are bulk data it consumed (pixels, PICT).
"""

import re
from dataclasses import dataclass, field

UNKNOWN_FIELD = re.compile(r"(?:^|[,:(\[])((?:f|g|unkn?|fl)\d*\??|[A-Za-z]+\?)=")
ENTRY_NAME = re.compile(r"Entries\(([^)]*)\)")


@dataclass
class DumpLine:
    offset: int
    note: str
    size: int

    @property
    def zone(self) -> str:
        """`GroupDef` for `Entries(GroupDef):…` and for `GroupDef-1:…`."""
        found = ENTRY_NAME.search(self.note)
        if found:
            return found.group(1)
        return re.split(r"[-:(\[,]", self.note.strip("[]"), maxsplit=1)[0] or "?"

    @property
    def unknown_fields(self) -> int:
        return len(UNKNOWN_FIELD.findall(self.note)) + self.note.count("###")


@dataclass
class Dump:
    lines: list[DumpLine] = field(default_factory=list)
    skipped: int = 0

    def explained_bytes(self) -> int:
        return sum(line.size for line in self.lines if line.note)

    def unexplained_bytes(self) -> int:
        return sum(line.size for line in self.lines if not line.note)


def split_note(rest: str) -> tuple[str, str]:
    """Separates a leading balanced `[...]` note from the hex that follows."""
    if not rest.startswith("["):
        return "", rest
    depth = 0
    for index, char in enumerate(rest):
        depth += {"[": 1, "]": -1}.get(char, 0)
        if depth == 0:
            return rest[1:index], rest[index + 1 :]
    return rest[1:], ""


def parse_dump(text: str) -> Dump:
    dump = Dump()
    for raw in text.splitlines():
        if raw.startswith("Skip : "):
            start, end = raw[7:].split("-")
            dump.skipped += int(end, 16) - int(start, 16) + 1
            continue
        if len(raw) < 7 or raw[6] != " ":
            continue
        try:
            offset = int(raw[:6], 16)
        except ValueError:
            continue
        note, hex_part = split_note(raw[7:])
        size = len(re.sub(r"[^0-9a-fA-F]", "", hex_part)) // 2
        dump.lines.append(DumpLine(offset, note, size))
    return dump

"""Shows how `cwk` orders text frames against libmwaw's text for one file.

Usage: frame_trace.py CWK FILE [ORACLE]

Prints every graphics zone with its zone links, then every text frame
with its length and where its first characters appear in the oracle
(`corpus/oracle/<source>/<file>.txt` by default) and in our text,
whitespace removed.
"""

import json
import subprocess
import sys


def norm(text: str) -> str:
    return "".join(text.split())


def links(zone) -> list[str]:
    found = []
    for item in zone["objects"]:
        kind = item["kind"]
        if isinstance(kind, dict):
            name = next(iter(kind))
            if "zone_id" in kind[name]:
                found.append(f"{name[0]}{kind[name]['zone_id']}")
    return found


def main():
    cwk, path = sys.argv[1], sys.argv[2]
    oracle_path = sys.argv[3] if len(sys.argv) > 3 else path.replace("/files/", "/oracle/") + ".txt"
    with open(oracle_path, encoding="utf-8", errors="replace") as handle:
        oracle = norm(handle.read())
    doc = json.loads(subprocess.run([cwk, "json", path], capture_output=True, text=True, check=True).stdout)
    ours = norm(subprocess.run([cwk, "text", path], capture_output=True, text=True, check=True).stdout)
    print("match" if ours == oracle else f"ours {len(ours)} chars, oracle {len(oracle)}")
    for zone in doc["graphics"]:
        print("group", zone["zone_id"], links(zone))
    for frame in doc["text_frames"]:
        text = norm(bytes(frame["text"]).decode("mac_roman"))
        start = text[:20]
        where = oracle.find(start) if start else "-"
        print(frame["zone_id"], frame["position"], len(text), "at", where, "ours", ours.find(start), repr(start))


if __name__ == "__main__":
    main()
